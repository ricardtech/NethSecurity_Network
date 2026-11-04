<script setup>
import { ref, computed } from 'vue';
import { Search, ArrowRight, ShieldCheck, ShieldAlert, XCircle } from '@lucide/vue';
import { formatSpeed } from '../utils/format';

const props = defineProps({
  flows: { type: Array, required: true },
});

const emit = defineEmits(['drop-flow']);

const searchQuery = ref('');
const activeFilter = ref('all');

function isIpv6(ip) {
  return ip && ip.includes(':');
}

function formatIpv6InTwoLines(ip, port) {
  if (!ip) return { line1: '', line2: '' };
  if (!ip.includes(':')) {
    return { line1: ip + (port ? `:${port}` : ''), line2: '' };
  }

  const parts = ip.split(':');
  const mid = Math.ceil(parts.length / 2);
  const line1 = parts.slice(0, mid).join(':') + ':';
  const line2 = parts.slice(mid).join(':') + (port ? `:${port}` : '');
  return { line1, line2 };
}

function isIptvFlow(f) {
  // Ignora completamente conexões locais de administração e SSH
  if (f.dst_port === 22 || f.dst_port === 8443 || f.dst_port === 9090 || (f.dst_name && f.dst_name.includes('home.ricardtech.top'))) {
    return false;
  }

  const app = (f.app_name || '').toLowerCase();
  const dst = (f.dst_name || '').toLowerCase();
  const dstIp = (f.dst_ip || '').toLowerCase();

  // 1. Aplicação classificada como IPTV
  if (app.includes('iptv') || app.includes('ricard play')) {
    return true;
  }

  // 2. Domínios oficiais do ecossistema Xtream / Ricard Play
  if (dst.includes('ricpro.top') || dst.includes('rictv.top') || dst.includes('playmax')) {
    return true;
  }

  // 3. IPs de CDN / streaming conhecidos do IPTV
  if (dstIp.includes('2606:4700:3035') || dstIp.includes('2606:4700:3034') || dstIp === '23.26.127.31' || dstIp === '172.67.184.76' || dstIp === '104.21.43.188') {
    return true;
  }

  // 4. Portas clássicas de servidores Xtream IPTV
  const iptvPorts = [8000, 8080, 2095, 2096, 2082, 2083, 2052, 2053, 25461];
  if (iptvPorts.includes(f.dst_port) || iptvPorts.includes(f.src_port)) {
    return true;
  }

  return false;
}

const filteredFlows = computed(() => {
  return props.flows.filter((f) => {
    if (activeFilter.value === 'established' && !f.state.includes('ESTABLISHED')) return false;
    if (activeFilter.value === 'blocked' && f.status !== 'bloqueado') return false;
    if (activeFilter.value === 'highspeed' && (f.rx_speed_bps + f.tx_speed_bps) < 400000) return false;
    if (activeFilter.value === 'iptv' && !isIptvFlow(f)) return false;

    if (searchQuery.value) {
      const q = searchQuery.value.toLowerCase();
      const match =
        f.src_ip.includes(q) ||
        f.dst_ip.includes(q) ||
        f.src_name.toLowerCase().includes(q) ||
        f.dst_name.toLowerCase().includes(q) ||
        f.app_name.toLowerCase().includes(q) ||
        f.protocol.toLowerCase().includes(q);
      if (!match) return false;
    }
    return true;
  }).slice(0, 150);
});
</script>

<template>
  <div class="unifi-card">
    <!-- Toolbar de Filtros UniFi -->
    <div style="display: flex; align-items: center; justify-content: space-between; gap: 16px; margin-bottom: 22px; flex-wrap: wrap;">
      <!-- Search Input -->
      <div style="display: flex; align-items: center; gap: 10px; background: #17202e; border: 1px solid #222e40; padding: 9px 14px; border-radius: 8px; width: 340px;">
        <Search :size="16" color="#8e9cae" />
        <input 
          v-model="searchQuery" 
          type="text" 
          placeholder="Buscar por IP, nome, IPTV..."
          style="background: transparent; border: none; outline: none; color: #f8fafc; font-size: 13px; width: 100%;"
        />
      </div>

      <!-- Pills de Filtro -->
      <div style="display: flex; gap: 8px; flex-wrap: wrap;">
        <button 
          v-for="pill in [
            { id: 'all', label: 'Todos os Fluxos' },
            { id: 'iptv', label: '📺 IPTV (Ricard Play)' },
            { id: 'established', label: 'Conectados (ESTABLISHED)' },
            { id: 'highspeed', label: 'Alta Velocidade (> 50 KB/s)' },
            { id: 'blocked', label: 'Bloqueados / Drop' }
          ]"
          :key="pill.id"
          :style="{
            background: activeFilter === pill.id ? (pill.id === 'iptv' ? '#d97706' : '#0070f3') : '#17202e',
            color: activeFilter === pill.id ? '#fff' : '#8e9cae',
            border: '1px solid ' + (activeFilter === pill.id ? (pill.id === 'iptv' ? '#d97706' : '#0070f3') : '#222e40'),
            padding: '7px 14px',
            borderRadius: '6px',
            fontSize: '12px',
            fontWeight: '600',
            cursor: 'pointer',
            transition: 'all 0.2s'
          }"
          @click="activeFilter = pill.id"
        >
          {{ pill.label }}
        </button>
      </div>

      <div style="font-size: 13px; color: #8e9cae;">
        Exibindo <strong style="color: #f8fafc;">{{ filteredFlows.length }}</strong> fluxos
      </div>
    </div>

    <!-- Tabela de Live Flows UniFi Network 11 -->
    <div class="unifi-table-box">
      <table class="unifi-table">
        <thead>
          <tr>
            <th>Horário</th>
            <th>Origem (Cliente)</th>
            <th style="width: 24px;"></th>
            <th>Destino (Link & País)</th>
            <th>Aplicação / DPI</th>
            <th>Protocolo</th>
            <th>Velocidade</th>
            <th>Status</th>
            <th style="text-align: right;">Ações</th>
          </tr>
        </thead>
        <tbody>
          <tr v-if="filteredFlows.length === 0">
            <td colspan="9" style="text-align: center; color: #8e9cae; padding: 36px;">
              Nenhum fluxo encontrado para os filtros atuais.
            </td>
          </tr>
          <tr v-for="flow in filteredFlows" :key="flow.id">
            <td style="font-family: monospace; font-size: 11px;">{{ flow.timestamp }}</td>
            <td>
              <div style="display: flex; flex-direction: column;">
                <strong :style="{ color: flow.src_name.includes('Dispositivo') || flow.src_name.includes('Cliente') ? '#94a3b8' : '#f8fafc', fontSize: '13px' }">
                  {{ flow.src_name }}
                </strong>

                <!-- Badge IPv6 Quebrado em 2 linhas estilo Play Max -->
                <div v-if="isIpv6(flow.src_ip)" class="ipv6-badge-playmax">
                  <div class="ipv6-line">{{ formatIpv6InTwoLines(flow.src_ip, flow.src_port).line1 }}</div>
                  <div class="ipv6-line">{{ formatIpv6InTwoLines(flow.src_ip, flow.src_port).line2 }}</div>
                </div>

                <!-- Badge IPv4 padrão -->
                <div v-else class="ipv4-badge-playmax">
                  {{ flow.src_ip }}<span v-if="flow.src_port">:{{ flow.src_port }}</span>
                </div>
              </div>
            </td>
            <td style="color: #0070f3; font-weight: bold;">
              <ArrowRight :size="14" />
            </td>
            <td>
              <div style="display: flex; align-items: flex-start; gap: 8px;">
                <span style="font-size: 18px; margin-top: 2px;" :title="flow.country_code ? 'País: ' + flow.country_code : 'Destino'">
                  {{ flow.country_flag || '🌐' }}
                </span>
                <div style="display: flex; flex-direction: column;">
                  <div style="display: flex; align-items: center; gap: 6px;">
                    <strong :style="{ 
                      color: flow.dst_name.includes('.') || flow.dst_name.includes('Globo') || flow.dst_name.includes('Google') || flow.dst_name.includes('Telegram') ? '#38bdf8' : '#f8fafc', 
                      fontSize: '13px' 
                    }">
                      {{ flow.dst_name }}
                    </strong>
                    <span v-if="flow.country_code" style="font-size: 10px; color: #8e9cae; background: #1f2838; padding: 1px 4px; border-radius: 4px; font-weight: 600;">
                      {{ flow.country_code }}
                    </span>
                  </div>

                  <!-- Badge IPv6 Quebrado em 2 linhas estilo Play Max no Destino -->
                  <div v-if="isIpv6(flow.dst_ip)" class="ipv6-badge-playmax">
                    <div class="ipv6-line">{{ formatIpv6InTwoLines(flow.dst_ip, flow.dst_port).line1 }}</div>
                    <div class="ipv6-line">{{ formatIpv6InTwoLines(flow.dst_ip, flow.dst_port).line2 }}</div>
                  </div>

                  <!-- Badge IPv4 padrão no Destino -->
                  <div v-else class="ipv4-badge-playmax">
                    {{ flow.dst_ip }}<span v-if="flow.dst_port">:{{ flow.dst_port }}</span>
                  </div>
                </div>
              </div>
            </td>
            <td>
              <!-- Badge Especial para IPTV -->
              <span 
                v-if="flow.app_name.includes('IPTV')"
                style="display: inline-flex; align-items: center; gap: 6px; padding: 4px 9px; border-radius: 6px; background: rgba(245, 158, 11, 0.16); color: #fbbf24; border: 1px solid rgba(245, 158, 11, 0.3); font-size: 12px; font-weight: 700;"
              >
                📺 {{ flow.app_name }}
              </span>
              <span 
                v-else
                style="display: inline-flex; align-items: center; gap: 6px; padding: 4px 8px; border-radius: 6px; background: rgba(0, 112, 243, 0.12); color: #38bdf8; font-size: 12px; font-weight: 500;"
              >
                {{ flow.app_name }}
              </span>
            </td>
            <td style="font-family: monospace;">
              <strong>{{ flow.protocol }}</strong>
              <span style="font-size: 10px; color: #56657a; display: block;">{{ flow.state }}</span>
            </td>
            <td style="font-family: monospace;">
              <div style="color: #38bdf8; font-weight: 600;">↓ {{ formatSpeed(flow.rx_speed_bps) }}</div>
              <div style="color: #34d399; font-size: 11px;">↑ {{ formatSpeed(flow.tx_speed_bps) }}</div>
            </td>
            <td>
              <span :class="['badge-status', flow.status]">
                {{ flow.status === 'bloqueado' ? 'BLOQUEADO' : 'PERMITIDO' }}
              </span>
            </td>
            <td style="text-align: right;">
              <button 
                style="background: transparent; border: 1px solid rgba(239, 68, 68, 0.35); color: #ef4444; padding: 5px 10px; border-radius: 6px; font-size: 11px; font-weight: 600; cursor: pointer; transition: all 0.2s;"
                @click.stop="emit('drop-flow', flow.id)"
                title="Encerrar conexão no conntrack do kernel"
              >
                Encerrar
              </button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>
