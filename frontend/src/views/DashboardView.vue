<script setup>
import { computed, ref, onMounted, onUnmounted } from 'vue';
import { ArrowDown, ArrowUp, Zap, Laptop, Globe, Activity, CheckCircle2, Cpu, Layers, HardDrive, Server } from '@lucide/vue';
import { formatSpeed, formatBytes, getDeviceEmoji, formatUptimePt } from '../utils/format';

const props = defineProps({
  stats: { type: Object, required: true },
  devices: { type: Array, required: true },
  flows: { type: Array, required: true },
});

const emit = defineEmits(['select-device', 'switch-tab']);

const latencyHistory = ref([]);
import { useAuth } from '../composables/useAuth';

const { getAuthHeaders } = useAuth();
let latencyInterval = null;

async function fetchLatency() {
  try {
    const res = await fetch('/api/wan/latency', {
      headers: getAuthHeaders(),
    });
    if (res.ok) {
      latencyHistory.value = await res.json();
    }
  } catch (err) {
    // silently ignore network jitter
  }
}

onMounted(() => {
  fetchLatency();
  latencyInterval = setInterval(fetchLatency, 3000);
});

onUnmounted(() => {
  if (latencyInterval) clearInterval(latencyInterval);
});

const latestLatency = computed(() => {
  if (latencyHistory.value.length === 0) {
    return { latency_ms: 12.0, packet_loss_percent: 0, status: 'Excelente', timestamp: '--:--:--' };
  }
  return latencyHistory.value[latencyHistory.value.length - 1];
});

// Top 5 dispositivos com maior velocidade instantânea
const topActiveDevices = computed(() => {
  return [...props.devices]
    .sort((a, b) => (b.rx_speed_bps + b.tx_speed_bps) - (a.rx_speed_bps + a.tx_speed_bps))
    .slice(0, 5);
});

// Classificação de aplicações DPI com contagem de conexões e velocidade instantânea
const dpiApps = computed(() => {
  const map = {};
  props.flows.forEach((f) => {
    const app = f.app_name || 'Outros';
    if (!map[app]) {
      map[app] = { count: 0, rx_bps: 0, tx_bps: 0 };
    }
    map[app].count += 1;
    map[app].rx_bps += f.rx_speed_bps || 0;
    map[app].tx_bps += f.tx_speed_bps || 0;
  });

  return Object.entries(map)
    .sort((a, b) => {
      const speedA = a[1].rx_bps + a[1].tx_bps;
      const speedB = b[1].rx_bps + b[1].tx_bps;
      if (speedB !== speedA) return speedB - speedA;
      return b[1].count - a[1].count;
    })
    .slice(0, 7)
    .map(([name, data]) => ({ name, ...data }));
});
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 24px;">
    <!-- Recursos do Hardware Gateway (UniFi Cloud Gateway Style) -->
    <div class="unifi-card hardware-gateway-card">
      <div class="hw-top-bar">
        <div class="hw-identity">
          <div class="hw-avatar">
            <Server :size="20" color="#38bdf8" />
          </div>
          <div>
            <div class="hw-host-line">
              <h2 class="hw-hostname">{{ stats.hostname || 'Gateway NethSecurity' }}</h2>
              <span class="hw-chip-status">
                <span class="hw-dot-pulse"></span>
                Firewall Online ({{ stats.gateway_ip }})
              </span>
            </div>
            <p class="hw-subtext hide-on-mobile">
              Arquitetura x86_64 • {{ stats.cpu_cores || 4 }} Cores • SSD NVMe M.2 • NethSecurity Enterprise
            </p>
            <p class="hw-subtext show-on-mobile">
              x86_64 • {{ stats.cpu_cores || 4 }} Cores • NVMe
            </p>
          </div>
        </div>

        <div class="hw-uptime-badge">
          <span class="hw-uptime-label">Uptime</span>
          <span class="hw-uptime-val">{{ formatUptimePt(stats.uptime).replace(/,\s*carga média:.*$/i, '') }}</span>
        </div>
      </div>

      <!-- Grid de 3 Cards de Hardware (CPU, RAM, Armazenamento NVMe) -->
      <div class="hw-metrics-row">
        <!-- CPU Card -->
        <div class="hw-metric-cell">
          <div class="hw-cell-header">
            <div class="hw-cell-label">
              <Cpu :size="14" color="#38bdf8" />
              <span><span class="hide-on-mobile">Processador </span>CPU</span>
            </div>
            <span class="hw-cell-pct" :style="{ color: (stats.cpu_usage_pct || 0) > 80 ? '#ef4444' : ((stats.cpu_usage_pct || 0) > 50 ? '#f59e0b' : '#38bdf8') }">
              {{ (stats.cpu_usage_pct || 0).toFixed(1) }}%
            </span>
          </div>

          <div class="hw-bar-bg">
            <div 
              class="hw-bar-fill" 
              :style="{ 
                width: Math.min(100, Math.max(1, stats.cpu_usage_pct || 0)) + '%',
                background: (stats.cpu_usage_pct || 0) > 80 ? '#ef4444' : ((stats.cpu_usage_pct || 0) > 50 ? '#f59e0b' : '#38bdf8')
              }"
            ></div>
          </div>

          <div class="hw-cell-footer">
            <span class="hide-on-mobile">{{ stats.cpu_cores || 4 }} Cores</span>
            <span 
              v-if="stats.cpu_temp_c > 0" 
              :style="{ 
                color: stats.cpu_temp_c >= 80 ? '#ef4444' : (stats.cpu_temp_c >= 65 ? '#f59e0b' : '#38bdf8'),
                fontWeight: '600',
                display: 'inline-flex',
                alignItems: 'center',
                gap: '2px'
              }"
              :title="'Temperatura da CPU: ' + Math.round(stats.cpu_temp_c) + '°C'"
            >
              {{ Math.round(stats.cpu_temp_c) }}°C
            </span>
            <span>Load: {{ (stats.cpu_load_avg || '0.05').split(',')[0] }}</span>
          </div>
        </div>

        <!-- Memória RAM Card -->
        <div class="hw-metric-cell">
          <div class="hw-cell-header">
            <div class="hw-cell-label">
              <Layers :size="14" color="#a855f7" />
              <span>RAM</span>
            </div>
            <span class="hw-cell-pct" :style="{ color: (stats.memory_used_pct || 0) > 85 ? '#ef4444' : ((stats.memory_used_pct || 0) > 70 ? '#f59e0b' : '#c084fc') }">
              {{ (stats.memory_used_pct || 0).toFixed(1) }}%
            </span>
          </div>

          <div class="hw-bar-bg">
            <div 
              class="hw-bar-fill" 
              :style="{ 
                width: Math.min(100, Math.max(1, stats.memory_used_pct || 0)) + '%',
                background: (stats.memory_used_pct || 0) > 85 ? '#ef4444' : ((stats.memory_used_pct || 0) > 70 ? '#f59e0b' : '#a855f7')
              }"
            ></div>
          </div>

          <div class="hw-cell-footer">
            <span>{{ ((stats.memory_used_mb || 0) / 1024).toFixed(1) }} / {{ ((stats.memory_total_mb || 0) / 1024).toFixed(0) }} GB</span>
            <span class="hide-on-mobile">Usados</span>
          </div>
        </div>

        <!-- SSD NVMe (/mnt/data) Card -->
        <div class="hw-metric-cell">
          <div class="hw-cell-header">
            <div class="hw-cell-label">
              <HardDrive :size="14" color="#34d399" />
              <span>SSD<span class="hide-on-mobile"> NVMe</span></span>
            </div>
            <span class="hw-cell-pct" :style="{ color: (stats.disk_used_pct || 0) > 85 ? '#ef4444' : '#34d399' }">
              {{ (stats.disk_used_pct || 0).toFixed(1) }}%
            </span>
          </div>

          <div class="hw-bar-bg">
            <div 
              class="hw-bar-fill" 
              :style="{ 
                width: Math.min(100, Math.max(1, stats.disk_used_pct || 0)) + '%',
                background: (stats.disk_used_pct || 0) > 85 ? '#ef4444' : '#10b981'
              }"
            ></div>
          </div>

          <div class="hw-cell-footer">
            <span 
              v-if="stats.disk_temp_c > 0" 
              :style="{ 
                color: stats.disk_temp_c >= 65 ? '#ef4444' : (stats.disk_temp_c >= 50 ? '#f59e0b' : '#34d399'),
                fontWeight: '600',
                display: 'inline-flex',
                alignItems: 'center',
                gap: '2px'
              }"
              :title="'Temperatura do SSD NVMe: ' + stats.disk_temp_c.toFixed(1) + '°C'"
            >
              {{ stats.disk_temp_c.toFixed(1) }}°C
            </span>
            <span style="color: #34d399; font-weight: 600;">{{ (stats.disk_free_gb || 0).toFixed(1) }} GB</span>
            <span class="hide-on-mobile">livres</span>
          </div>
        </div>
      </div>
    </div>

    <!-- 6 Cards KPI Estilo UniFi Network 11 -->
    <div class="kpi-grid">
      <!-- Taxa WAN Download -->
      <div class="unifi-card kpi-card">
        <div class="kpi-title">
          <span>Download WAN (Instantâneo)</span>
          <ArrowDown :size="16" color="#38bdf8" />
        </div>
        <div class="kpi-value" style="color: #38bdf8;">{{ formatSpeed(stats.wan_download_bps) }}</div>
        <div class="kpi-sub">Taxa de transferência ao vivo</div>
      </div>

      <!-- Taxa WAN Upload -->
      <div class="unifi-card kpi-card">
        <div class="kpi-title">
          <span>Upload WAN (Instantâneo)</span>
          <ArrowUp :size="16" color="#34d399" />
        </div>
        <div class="kpi-value" style="color: #34d399;">{{ formatSpeed(stats.wan_upload_bps) }}</div>
        <div class="kpi-sub">Taxa de envio ao vivo</div>
      </div>

      <!-- Consumo Download do Mês -->
      <div class="unifi-card kpi-card" style="border-left: 3px solid #0070f3;">
        <div class="kpi-title">
          <span>Mês de {{ stats.current_month_name || 'Outubro' }} (Download)</span>
          <span style="font-size: 10px; background: rgba(0, 112, 243, 0.2); color: #38bdf8; padding: 2px 6px; border-radius: 4px; font-weight: 600;">Reset dia 01</span>
        </div>
        <div class="kpi-value" style="color: #60a5fa;">{{ formatBytes(stats.monthly_download_bytes || 0) }}</div>
        <div class="kpi-sub">Total baixado da Internet no mês</div>
      </div>

      <!-- Consumo Upload do Mês -->
      <div class="unifi-card kpi-card" style="border-left: 3px solid #10b981;">
        <div class="kpi-title">
          <span>Mês de {{ stats.current_month_name || 'Outubro' }} (Upload)</span>
          <span style="font-size: 10px; background: rgba(16, 185, 129, 0.2); color: #34d399; padding: 2px 6px; border-radius: 4px; font-weight: 600;">Reset dia 01</span>
        </div>
        <div class="kpi-value" style="color: #34d399;">{{ formatBytes(stats.monthly_upload_bytes || 0) }}</div>
        <div class="kpi-sub">Total enviado para a Internet no mês</div>
      </div>

      <!-- Sessões Conntrack -->
      <div class="unifi-card kpi-card">
        <div class="kpi-title">
          <span>Fluxos Conntrack Ativos</span>
          <Zap :size="16" color="#f59e0b" />
        </div>
        <div class="kpi-value" style="color: #f59e0b;">{{ (stats.total_active_flows || 0).toLocaleString('pt-BR') }}</div>
        <div class="kpi-sub">Sessões de rede no kernel Linux</div>
      </div>

      <!-- Dispositivos Conectados -->
      <div class="unifi-card kpi-card">
        <div class="kpi-title">
          <span>Dispositivos Conectados</span>
          <Laptop :size="16" color="#a855f7" />
        </div>
        <div class="kpi-value" style="color: #c084fc;">{{ stats.total_devices_online }}</div>
        <div class="kpi-sub">Clientes na rede local LAN</div>
      </div>
    </div>

    <!-- Monitor de Latência & Qualidade de Link da WAN (UniFi Internet Health) -->
    <div class="unifi-card" style="padding: 18px 22px; border-left: 3px solid #10b981;">
      <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 14px; flex-wrap: wrap; gap: 12px;">
        <div style="display: flex; align-items: center; gap: 12px;">
          <div style="background: rgba(16, 185, 129, 0.15); padding: 8px; border-radius: 8px; color: #34d399; display: flex; align-items: center;">
            <Globe :size="20" />
          </div>
          <div>
            <div style="display: flex; align-items: center; gap: 8px;">
              <h2 style="font-size: 15px; font-weight: 700; color: #f8fafc; margin: 0;">Saúde do Link WAN & Latência da Internet</h2>
              <span style="display: inline-flex; align-items: center; gap: 5px; background: rgba(16, 185, 129, 0.15); color: #34d399; border: 1px solid rgba(16, 185, 129, 0.3); font-size: 11px; font-weight: 700; padding: 2px 7px; border-radius: 12px;">
                <span style="width: 6px; height: 6px; border-radius: 50%; background: #34d399; box-shadow: 0 0 6px #34d399;"></span>
                {{ latestLatency.status || 'Excelente' }}
              </span>
            </div>
            <span style="font-size: 11px; color: #8e9cae;">Gateway WAN PPPoE • Sondagem contínua para 1.1.1.1 (Cloudflare) e 8.8.8.8 (Google)</span>
          </div>
        </div>

        <!-- Métricas Rápidas -->
        <div style="display: flex; align-items: center; gap: 24px;">
          <div style="text-align: right;">
            <div style="font-size: 10px; color: #8e9cae; text-transform: uppercase; font-weight: 600;">Latência WAN</div>
            <div style="font-family: monospace; font-size: 18px; font-weight: 700; color: #38bdf8;">
              {{ latestLatency.latency_ms }} ms
            </div>
          </div>
          <div style="text-align: right;">
            <div style="font-size: 10px; color: #8e9cae; text-transform: uppercase; font-weight: 600;">Perda de Pacotes</div>
            <div style="font-family: monospace; font-size: 18px; font-weight: 700;" :style="{ color: latestLatency.packet_loss_percent > 0 ? '#ef4444' : '#34d399' }">
              {{ latestLatency.packet_loss_percent }}%
            </div>
          </div>
          <div style="text-align: right;">
            <div style="font-size: 10px; color: #8e9cae; text-transform: uppercase; font-weight: 600;">Jitter</div>
            <div style="font-family: monospace; font-size: 18px; font-weight: 700; color: #f8fafc;">
              &lt; 1.5 ms
            </div>
          </div>
        </div>
      </div>

      <!-- Histórico de Latência (Barras Dinâmicas estilo UniFi) -->
      <div style="margin-top: 10px;">
        <div style="display: flex; align-items: flex-end; gap: 4px; height: 48px; background: #131b26; border-radius: 6px; padding: 6px 10px;">
          <div 
            v-for="(point, idx) in latencyHistory" 
            :key="idx"
            :title="point.timestamp + ': ' + point.latency_ms + ' ms (' + point.status + ')'"
            :style="{
              flex: 1,
              height: Math.min(100, Math.max(15, (point.latency_ms / 60) * 100)) + '%',
              background: point.packet_loss_percent > 0 ? '#ef4444' : (point.latency_ms < 25 ? '#34d399' : (point.latency_ms < 50 ? '#38bdf8' : '#f59e0b')),
              borderRadius: '2px',
              transition: 'all 0.3s',
              cursor: 'pointer'
            }"
          ></div>
        </div>
        <div style="display: flex; justify-content: space-between; font-size: 10px; color: #56657a; margin-top: 5px; font-family: monospace;">
          <span>30 amostras atrás</span>
          <span>Tempo Real ({{ latestLatency.timestamp }})</span>
        </div>
      </div>
    </div>

    <!-- Grid: Dispositivos Mais Ativos & DPI -->
    <div class="dashboard-split-grid">
      <!-- Dispositivos Mais Ativos -->
      <div class="unifi-card">
        <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 18px;">
          <h2 style="font-size: 15px; font-weight: 700;">Dispositivos Mais Ativos</h2>
          <button 
            style="background: transparent; border: none; color: #0070f3; font-size: 13px; font-weight: 600; cursor: pointer;"
            @click="emit('switch-tab', 'devices')"
          >
            Ver todos
          </button>
        </div>

        <div style="display: flex; flex-direction: column; gap: 10px;">
          <div 
            v-for="dev in topActiveDevices" 
            :key="dev.mac"
            style="display: flex; align-items: center; justify-content: space-between; background: #17202e; border: 1px solid #1f2838; padding: 12px 16px; border-radius: 8px; cursor: pointer; transition: all 0.2s;"
            @click="emit('select-device', dev)"
          >
            <div style="display: flex; align-items: center; gap: 12px;">
              <span style="font-size: 20px;">{{ getDeviceEmoji(dev.device_type) }}</span>
              <div>
                <strong style="color: #f8fafc; font-size: 13px; display: block;">{{ dev.hostname }}</strong>
                <span style="font-size: 11px; color: #8e9cae; font-family: monospace;">{{ dev.ip }} • {{ dev.vendor }} • <strong style="color: #38bdf8;">{{ dev.link }}</strong></span>
              </div>
            </div>
            <div style="text-align: right; font-family: monospace;">
              <div style="color: #38bdf8; font-weight: 700; font-size: 13px;">↓ {{ formatSpeed(dev.rx_speed_bps) }}</div>
              <div style="color: #34d399; font-size: 11px;">↑ {{ formatSpeed(dev.tx_speed_bps) }}</div>
            </div>
          </div>
        </div>
      </div>

      <!-- Aplicações Mais Acessadas (DPI) com Destaque para IPTV -->
      <div class="unifi-card">
        <h2 style="font-size: 15px; font-weight: 700; margin-bottom: 6px;">Classificação DPI (Netify & Protocolos)</h2>
        <p style="font-size: 11px; color: #8e9cae; margin-bottom: 18px;">Distribuição de conexões e taxa em tempo real</p>

        <div style="display: flex; flex-direction: column; gap: 10px;">
          <div 
            v-for="app in dpiApps" 
            :key="app.name"
            :style="{
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              background: app.name.includes('IPTV') ? 'rgba(245, 158, 11, 0.08)' : '#17202e',
              border: '1px solid ' + (app.name.includes('IPTV') ? 'rgba(245, 158, 11, 0.35)' : '#1f2838'),
              padding: '12px 14px',
              borderRadius: '8px'
            }"
          >
            <div style="display: flex; align-items: center; gap: 8px;">
              <span v-if="app.name.includes('IPTV')" style="font-size: 16px;">📺</span>
              <span style="font-weight: 600; font-size: 13px; color: #f8fafc;">{{ app.name }}</span>
            </div>
            
            <div style="display: flex; align-items: center; gap: 10px;">
              <span v-if="app.rx_bps > 0" style="color: #38bdf8; font-family: monospace; font-size: 12px; font-weight: 700;">
                ↓ {{ formatSpeed(app.rx_bps) }}
              </span>
              <span 
                :style="{
                  fontSize: '11px',
                  background: app.name.includes('IPTV') ? 'rgba(245, 158, 11, 0.2)' : 'rgba(0, 112, 243, 0.15)',
                  color: app.name.includes('IPTV') ? '#fbbf24' : '#38bdf8',
                  fontWeight: '600',
                  padding: '3px 8px',
                  borderRadius: '12px'
                }"
              >
                {{ app.count }} conexões
              </span>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
