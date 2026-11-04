<script setup>
import { ref, computed } from 'vue';
import { Search } from '@lucide/vue';
import { formatSpeed, formatBytes, getDeviceEmoji } from '../utils/format';

const props = defineProps({
  devices: { type: Array, required: true },
});

const emit = defineEmits(['select-device', 'toggle-block']);

const searchQuery = ref('');
const activeFilter = ref('all');

// Calcular o maior tráfego mensal para calcular a porcentagem da barra
const maxMonthly = computed(() => {
  return Math.max(...props.devices.map((d) => d.monthly_bytes), 1);
});

const filteredDevices = computed(() => {
  return props.devices.filter((d) => {
    if (activeFilter.value !== 'all' && d.device_type !== activeFilter.value) return false;

    if (searchQuery.value) {
      const q = searchQuery.value.toLowerCase();
      const match =
        d.hostname.toLowerCase().includes(q) ||
        d.ip.includes(q) ||
        d.mac.toLowerCase().includes(q) ||
        d.vendor.toLowerCase().includes(q) ||
        d.link.toLowerCase().includes(q);
      if (!match) return false;
    }
    return true;
  });
});
</script>

<template>
  <div class="unifi-card">
    <!-- Toolbar de Filtros UniFi -->
    <div style="display: flex; align-items: center; justify-content: space-between; gap: 16px; margin-bottom: 22px; flex-wrap: wrap;">
      <!-- Search Input -->
      <div style="display: flex; align-items: center; gap: 10px; background: #17202e; border: 1px solid #222e40; padding: 9px 14px; border-radius: 8px; width: 380px;">
        <Search :size="16" color="#8e9cae" />
        <input 
          v-model="searchQuery" 
          type="text" 
          placeholder="Buscar dispositivo por nome, fabricante, IP ou link..."
          style="background: transparent; border: none; outline: none; color: #f8fafc; font-size: 13px; width: 100%;"
        />
      </div>

      <!-- Pills de Filtro -->
      <div style="display: flex; gap: 8px; flex-wrap: wrap;">
        <button 
          v-for="pill in [
            { id: 'all', label: 'Todos' },
            { id: 'smartphone', label: 'Smartphones' },
            { id: 'desktop', label: 'Computadores' },
            { id: 'tv', label: 'Smart TVs' },
            { id: 'smartplug', label: 'Tomadas IoT' },
            { id: 'router', label: 'Roteadores / APs' }
          ]"
          :key="pill.id"
          :style="{
            background: activeFilter === pill.id ? '#0070f3' : '#17202e',
            color: activeFilter === pill.id ? '#fff' : '#8e9cae',
            border: '1px solid ' + (activeFilter === pill.id ? '#0070f3' : '#222e40'),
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
        Total: <strong style="color: #f8fafc;">{{ filteredDevices.length }}</strong> dispositivos
      </div>
    </div>

    <!-- Tabela de Dispositivos UniFi Network 11 -->
    <div class="unifi-table-box">
      <table class="unifi-table">
        <thead>
          <tr>
            <th>Dispositivo</th>
            <th>Endereço IP</th>
            <th>Endereço MAC</th>
            <th>Fabricante</th>
            <th>Conexão / Link</th>
            <th>Velocidade Atual</th>
            <th>Tráfego no Mês</th>
            <th>Status</th>
            <th style="text-align: right;">Controle</th>
          </tr>
        </thead>
        <tbody>
          <tr v-if="filteredDevices.length === 0">
            <td colspan="9" style="text-align: center; color: #8e9cae; padding: 36px;">
              Nenhum dispositivo encontrado.
            </td>
          </tr>
          <tr 
            v-for="d in filteredDevices" 
            :key="d.mac"
            @click="emit('select-device', d)"
            title="Clique para ver conexões ativas e histórico deste dispositivo"
          >
            <td>
              <div style="display: flex; align-items: center; gap: 12px;">
                <span style="font-size: 22px;">{{ getDeviceEmoji(d.device_type) }}</span>
                <div>
                  <strong style="color: #f8fafc; font-size: 13px; display: block;">{{ d.hostname }}</strong>
                  <span style="font-size: 11px; color: #8e9cae;">{{ d.device_type.toUpperCase() }}</span>
                </div>
              </div>
            </td>
            <td style="font-family: monospace; font-weight: 600;">
              {{ d.ip }}
              <span 
                :style="{
                  fontSize: '10px',
                  padding: '2px 6px',
                  borderRadius: '4px',
                  marginLeft: '6px',
                  fontWeight: '600',
                  background: d.ip_type === 'Estático' ? 'rgba(168, 85, 247, 0.15)' : 'rgba(100, 116, 139, 0.15)',
                  color: d.ip_type === 'Estático' ? '#c084fc' : '#94a3b8'
                }"
              >
                {{ d.ip_type }}
              </span>
            </td>
            <td style="font-family: monospace; font-size: 11px; color: #8e9cae;">{{ d.mac.toUpperCase() }}</td>
            <td>
              <span style="background: #1f2a3c; color: #e2e8f0; padding: 3px 8px; border-radius: 4px; font-size: 11px; font-weight: 500;">
                {{ d.vendor }}
              </span>
            </td>
            <td>
              <span 
                :class="['badge-link', d.link.includes('GbE') || d.link.includes('Cabo') ? 'gbe' : 'wifi']"
              >
                {{ d.link.includes('GbE') ? '🔌' : '📶' }} {{ d.link }}
              </span>
            </td>
            <td style="font-family: monospace;">
              <div style="color: #38bdf8; font-weight: 600;">↓ {{ formatSpeed(d.rx_speed_bps) }}</div>
              <div style="color: #34d399; font-size: 11px;">↑ {{ formatSpeed(d.tx_speed_bps) }}</div>
            </td>
            <td>
              <div style="display: flex; flex-direction: column; gap: 4px; min-width: 120px;">
                <span style="font-family: monospace; font-size: 11px; font-weight: 700; color: #f8fafc;">
                  {{ formatBytes(d.monthly_bytes) }}
                </span>
                <div style="width: 100%; height: 6px; background: #1f2838; border-radius: 3px; overflow: hidden;">
                  <div 
                    style="height: 100%; background: linear-gradient(90deg, #0070f3, #38bdf8); border-radius: 3px;"
                    :style="{ width: Math.min(Math.round((d.monthly_bytes / maxMonthly) * 100), 100) + '%' }"
                  ></div>
                </div>
              </div>
            </td>
            <td>
              <span style="background: rgba(16, 185, 129, 0.12); color: #10b981; padding: 2px 8px; border-radius: 12px; font-size: 11px; font-weight: 700;">
                Online
              </span>
            </td>
            <td style="text-align: right;" @click.stop>
              <button 
                style="background: transparent; border: 1px solid #222e40; color: #8e9cae; padding: 6px 12px; border-radius: 6px; font-size: 11px; font-weight: 600; cursor: pointer; transition: all 0.2s;"
                @click="emit('toggle-block', d.ip, true)"
              >
                Pausar Acesso
              </button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>
