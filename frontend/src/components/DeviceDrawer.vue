<script setup>
import { computed, ref, watch } from 'vue';
import { X, ShieldAlert, ArrowDown, ArrowUp, Activity, Radar, CheckCircle2 } from '@lucide/vue';
import { formatSpeed, formatBytes, getDeviceEmoji } from '../utils/format';

const props = defineProps({
  device: {
    type: Object,
    default: null,
  },
  flows: {
    type: Array,
    default: () => [],
  },
});

const emit = defineEmits(['close', 'toggle-block']);

const isScanning = ref(false);
const scanResults = ref([]);
const scanCompleted = ref(false);

watch(() => props.device, () => {
  scanResults.value = [];
  scanCompleted.value = false;
  isScanning.value = false;
});

async function runPortScan() {
  if (!props.device || isScanning.value) return;
  isScanning.value = true;
  scanCompleted.value = false;
  scanResults.value = [];

  try {
    const res = await fetch(`/api/devices/${props.device.ip}/scan`, {
      method: 'POST',
    });
    if (res.ok) {
      scanResults.value = await res.json();
    }
  } catch (err) {
    console.error('Erro ao escanear portas:', err);
  } finally {
    isScanning.value = false;
    scanCompleted.value = true;
  }
}

// Filtrar fluxos que pertencem a este dispositivo
const deviceFlows = computed(() => {
  if (!props.device) return [];
  return props.flows.filter((f) => f.src_ip === props.device.ip).slice(0, 15);
});
</script>

<template>
  <div v-if="device" class="device-drawer-overlay" @click.self="emit('close')">
    <aside class="device-drawer">
      <!-- Cabeçalho do Drawer -->
      <div class="drawer-header">
        <div style="display: flex; align-items: center; gap: 12px;">
          <span style="font-size: 26px;">{{ getDeviceEmoji(device.device_type) }}</span>
          <div>
            <h2 style="font-size: 15px; font-weight: 700; color: #f8fafc;">{{ device.hostname }}</h2>
            <span style="font-size: 11px; color: #8e9cae;">{{ device.vendor }} • {{ device.device_type.toUpperCase() }}</span>
          </div>
        </div>
        <button 
          style="background: transparent; border: none; color: #8e9cae; cursor: pointer; padding: 6px;"
          @click="emit('close')"
        >
          <X :size="20" />
        </button>
      </div>

      <!-- Corpo do Drawer -->
      <div class="drawer-content">
        <!-- Estatísticas Instantâneas -->
        <div class="kpi-grid" style="grid-template-columns: 1fr 1fr; margin-bottom: 0;">
          <div class="unifi-card" style="padding: 14px;">
            <div class="drawer-label" style="display: flex; align-items: center; gap: 6px;">
              <ArrowDown :size="13" color="#38bdf8" /> Download Atual
            </div>
            <div style="font-size: 18px; font-weight: 700; font-family: monospace; color: #38bdf8; margin-top: 4px;">
              {{ formatSpeed(device.rx_speed_bps) }}
            </div>
          </div>
          <div class="unifi-card" style="padding: 14px;">
            <div class="drawer-label" style="display: flex; align-items: center; gap: 6px;">
              <ArrowUp :size="13" color="#34d399" /> Upload Atual
            </div>
            <div style="font-size: 18px; font-weight: 700; font-family: monospace; color: #34d399; margin-top: 4px;">
              {{ formatSpeed(device.tx_speed_bps) }}
            </div>
          </div>
        </div>

        <!-- Seção: Detalhes de Conexão -->
        <div class="drawer-section">
          <span class="drawer-label">Detalhes de Rede & Hardware</span>
          <div class="drawer-row">
            <span style="color: #8e9cae;">Endereço IP</span>
            <span class="val">{{ device.ip }} ({{ device.ip_type }})</span>
          </div>
          <div class="drawer-row">
            <span style="color: #8e9cae;">Endereço MAC</span>
            <span class="val">{{ device.mac.toUpperCase() }}</span>
          </div>
          <div class="drawer-row">
            <span style="color: #8e9cae;">Conexão / Link</span>
            <span class="val" style="color: #38bdf8;">{{ device.link }}</span>
          </div>
          <div class="drawer-row">
            <span style="color: #8e9cae;">Interface Local</span>
            <span class="val">{{ device.interface }}</span>
          </div>
          <div class="drawer-row">
            <span style="color: #8e9cae;">Tráfego Total do Mês</span>
            <span class="val" style="color: #f8fafc; font-weight: 700;">{{ formatBytes(device.monthly_bytes) }}</span>
          </div>
          <div class="drawer-row">
            <span style="color: #8e9cae;">Conexões Ativas</span>
            <span class="val">{{ device.active_flows }}</span>
          </div>
        </div>

        <!-- Seção: Conexões Ativas Deste Dispositivo -->
        <div class="drawer-section">
          <span class="drawer-label" style="display: flex; align-items: center; justify-content: space-between;">
            <span>Conexões Ativas no Kernel</span>
            <span style="font-size: 10px; color: #38bdf8;">{{ deviceFlows.length }} conexões</span>
          </span>

          <div v-if="deviceFlows.length === 0" style="font-size: 12px; color: #56657a; font-style: italic; padding: 12px 0;">
            Nenhuma conexão ativa deste cliente neste instante.
          </div>

          <div 
            v-for="flow in deviceFlows" 
            :key="flow.id"
            style="background: #17202e; border: 1px solid #1f2838; border-radius: 8px; padding: 10px; margin-bottom: 6px; font-size: 12px;"
          >
            <div style="display: flex; justify-content: space-between; margin-bottom: 4px;">
              <strong style="color: #f8fafc;">{{ flow.dst_name }}</strong>
              <span style="color: #38bdf8; font-family: monospace;">{{ formatSpeed(flow.rx_speed_bps) }}</span>
            </div>
            <div style="font-family: monospace; font-size: 11px; color: #8e9cae;">
              {{ flow.dst_ip }}:{{ flow.dst_port }} • {{ flow.protocol }} ({{ flow.state }})
            </div>
          </div>
        </div>

        <!-- Seção: Network Port Scanner da LAN (UniFi Network Scanner) -->
        <div class="drawer-section">
          <div style="display: flex; align-items: center; justify-content: space-between; margin-bottom: 8px;">
            <span class="drawer-label" style="margin-bottom: 0;">Scan de Portas & Vulnerabilidades</span>
            <button 
              :disabled="isScanning"
              @click="runPortScan"
              style="display: flex; align-items: center; gap: 6px; background: #0070f3; color: #fff; border: none; padding: 6px 12px; border-radius: 6px; font-size: 11px; font-weight: 600; cursor: pointer; transition: all 0.2s;"
              :style="{ opacity: isScanning ? 0.7 : 1 }"
            >
              <Radar :size="13" :class="{ 'spin-anim': isScanning }" />
              {{ isScanning ? 'Escaneando...' : 'Escanear Portas' }}
            </button>
          </div>

          <!-- Estado inicial sem scan -->
          <div v-if="!scanCompleted && !isScanning" style="font-size: 11px; color: #8e9cae; line-height: 1.4; padding: 6px 0;">
            Descubra portas e serviços abertos (Web HTTP/S, SSH, RTSP Câmeras, MQTT, NAS) para auditoria de segurança da LAN.
          </div>

          <!-- Estado durante scan -->
          <div v-else-if="isScanning" style="display: flex; align-items: center; gap: 8px; font-size: 12px; color: #38bdf8; padding: 10px 0;">
            <div class="spinner-small"></div>
            <span>Varrendo portas TCP comuns no cliente {{ device.ip }}...</span>
          </div>

          <!-- Estado concluído -->
          <div v-else-if="scanCompleted">
            <div v-if="scanResults.length === 0" style="background: rgba(16, 185, 129, 0.1); border: 1px solid rgba(16, 185, 129, 0.25); border-radius: 8px; padding: 10px; font-size: 12px; color: #34d399; display: flex; align-items: center; gap: 8px;">
              <CheckCircle2 :size="16" />
              <span>Nenhuma porta pública aberta detectada (Dispositivo seguro).</span>
            </div>

            <div v-else style="display: flex; flex-direction: column; gap: 6px;">
              <div 
                v-for="port in scanResults" 
                :key="port.port"
                style="display: flex; align-items: center; justify-content: space-between; background: #17202e; border: 1px solid rgba(0, 112, 243, 0.3); border-radius: 6px; padding: 7px 10px; font-size: 12px;"
              >
                <div style="display: flex; align-items: center; gap: 8px;">
                  <span style="font-family: monospace; font-weight: 700; color: #38bdf8;">:{{ port.port }}</span>
                  <span style="color: #f8fafc; font-weight: 500;">{{ port.service }}</span>
                </div>
                <span style="background: rgba(16, 185, 129, 0.2); color: #34d399; font-size: 10px; font-weight: 700; padding: 2px 6px; border-radius: 4px;">
                  ABERTA
                </span>
              </div>
            </div>
          </div>
        </div>

        <!-- Botões de Ação do Firewall -->
        <div class="drawer-section" style="margin-top: 10px;">
          <span class="drawer-label">Controle de Segurança</span>
          <button 
            style="display: flex; align-items: center; justify-content: center; gap: 8px; width: 100%; background: rgba(239, 68, 68, 0.15); border: 1px solid #ef4444; color: #ef4444; padding: 12px; border-radius: 8px; font-weight: 600; font-size: 13px; cursor: pointer; transition: all 0.2s;"
            @click="emit('toggle-block', device.ip, true)"
          >
            <ShieldAlert :size="16" />
            Bloquear Acesso à Internet no Firewall
          </button>
        </div>
      </div>
    </aside>
  </div>
</template>
