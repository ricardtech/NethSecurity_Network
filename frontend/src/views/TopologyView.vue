<script setup>
import { ref, computed } from 'vue';
import { Plus, Minus, RotateCcw } from '@lucide/vue';
import { formatSpeed, getDeviceEmoji } from '../utils/format';

const props = defineProps({
  devices: { type: Array, required: true },
  stats: { type: Object, required: true },
});

const emit = defineEmits(['select-device']);

// APs roteadores Intelbras
const apQuarto = computed(() => props.devices.find((d) => d.ip === '192.168.16.2' || (d.hostname.includes('Quarto') && d.hostname.includes('Roteador'))));
const apSala = computed(() => props.devices.find((d) => d.ip === '192.168.16.3' || (d.hostname.includes('Sala') && d.hostname.includes('Roteador'))));

// Clientes associados ao Roteador do Quarto (incluindo o Desktop conectado via cabo ao Roteador Quarto)
const quartoClients = computed(() => {
  return props.devices.filter((d) => {
    if (d.hostname.includes('Roteador')) return false;
    return d.connected_to === 'Roteador Quarto' || 
           d.hostname.includes('Desktop') || 
           d.hostname.includes('Ana') || 
           d.hostname.includes('Alana') || 
           d.hostname.includes('Aluisio') ||
           d.link.includes('Quarto');
  });
});

// Clientes associados ao Roteador da Sala e novos dispositivos
const salaClients = computed(() => {
  return props.devices.filter((d) => {
    if (d.hostname.includes('Roteador')) return false;
    return !quartoClients.value.some((q) => q.mac === d.mac);
  });
});

// Controle de Pan & Zoom Interativo (Estilo UniFi Network / Canvas)
const panX = ref(0);
const panY = ref(0);
const zoom = ref(1);
const isDragging = ref(false);
const dragStart = ref({ x: 0, y: 0 });

const handleMouseDown = (e) => {
  if (e.target.closest('button')) return;
  isDragging.value = true;
  dragStart.value = { x: e.clientX - panX.value, y: e.clientY - panY.value };
};

const handleMouseMove = (e) => {
  if (!isDragging.value) return;
  panX.value = e.clientX - dragStart.value.x;
  panY.value = e.clientY - dragStart.value.y;
};

const handleMouseUp = () => {
  isDragging.value = false;
};

const handleWheel = (e) => {
  e.preventDefault();
  const delta = e.deltaY < 0 ? 0.08 : -0.08;
  const newZoom = Math.min(Math.max(0.5, zoom.value + delta), 2.2);
  zoom.value = parseFloat(newZoom.toFixed(2));
};

const zoomIn = () => {
  zoom.value = Math.min(2.2, parseFloat((zoom.value + 0.15).toFixed(2)));
};

const zoomOut = () => {
  zoom.value = Math.max(0.5, parseFloat((zoom.value - 0.15).toFixed(2)));
};

const resetView = () => {
  panX.value = 0;
  panY.value = 0;
  zoom.value = 1;
};
</script>

<template>
  <div class="unifi-card" style="min-height: 740px; display: flex; flex-direction: column;">
    <!-- Cabeçalho da Topologia UniFi -->
    <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 16px; flex-wrap: wrap; gap: 12px;">
      <div>
        <h2 style="font-size: 16px; font-weight: 700;">Topologia de Rede (UniFi Tree Topology)</h2>
        <p style="font-size: 12px; color: #8e9cae;">Conexões reais por roteador • Arraste e use o scroll para aproximar</p>
      </div>
      <div style="display: flex; gap: 16px; font-size: 12px; font-weight: 600;">
        <span style="color: #34d399; display: flex; align-items: center; gap: 6px;">● Cabo GbE (1 Gbps)</span>
        <span style="color: #38bdf8; display: flex; align-items: center; gap: 6px;">● Wi-Fi (AP Sala)</span>
        <span style="color: #a855f7; display: flex; align-items: center; gap: 6px;">● Wi-Fi (AP Quarto)</span>
        <span style="color: #64748b; display: flex; align-items: center; gap: 6px;">○ Offline / Modo Avião</span>
      </div>
    </div>

    <!-- Canvas SVG Movível e com Zoom -->
    <div 
      style="flex: 1; background: #0b0f17; border: 1px solid #1a2332; border-radius: 12px; position: relative; overflow: hidden;"
      :style="{ cursor: isDragging ? 'grabbing' : 'grab' }"
      @mousedown="handleMouseDown"
      @mousemove="handleMouseMove"
      @mouseup="handleMouseUp"
      @mouseleave="handleMouseUp"
      @wheel="handleWheel"
    >
      <!-- Controles Flutuantes de Zoom UniFi -->
      <div style="position: absolute; bottom: 20px; right: 20px; z-index: 10; display: flex; align-items: center; gap: 6px; background: rgba(23, 32, 46, 0.9); border: 1px solid #222e40; padding: 6px; border-radius: 8px; backdrop-filter: blur(8px);">
        <button 
          style="background: transparent; border: none; color: #8e9cae; width: 30px; height: 30px; display: flex; align-items: center; justify-content: center; border-radius: 6px; cursor: pointer;"
          @click.stop="zoomIn" 
          title="Aproximar (Zoom In)"
        >
          <Plus :size="16" />
        </button>
        <span style="font-size: 11px; font-family: monospace; font-weight: 700; color: #f8fafc; padding: 0 4px;">
          {{ Math.round(zoom * 100) }}%
        </span>
        <button 
          style="background: transparent; border: none; color: #8e9cae; width: 30px; height: 30px; display: flex; align-items: center; justify-content: center; border-radius: 6px; cursor: pointer;"
          @click.stop="zoomOut" 
          title="Afastar (Zoom Out)"
        >
          <Minus :size="16" />
        </button>
        <div style="width: 1px; height: 18px; background: #222e40; margin: 0 4px;"></div>
        <button 
          style="background: transparent; border: none; color: #8e9cae; width: 30px; height: 30px; display: flex; align-items: center; justify-content: center; border-radius: 6px; cursor: pointer;"
          @click.stop="resetView" 
          title="Centralizar Visualização"
        >
          <RotateCcw :size="14" />
        </button>
      </div>

      <svg width="100%" height="700" viewBox="0 0 1100 700" style="user-select: none;">
        <defs>
          <radialGradient id="gwGlow" cx="50%" cy="50%" r="50%">
            <stop offset="0%" stop-color="#0070f3" stop-opacity="0.35"/>
            <stop offset="100%" stop-color="#0070f3" stop-opacity="0"/>
          </radialGradient>
          <filter id="glow" x="-20%" y="-20%" width="140%" height="140%">
            <feGaussianBlur stdDeviation="3" result="blur"/>
            <feComposite in="SourceGraphic" in2="blur" operator="over"/>
          </filter>
        </defs>

        <!-- Grupo com Transformação Reativa de Pan & Zoom -->
        <g :transform="`translate(${panX}, ${panY}) scale(${zoom})`" transform-origin="500 350">
          <!-- 1. Linha Internet -> NethSecurity (Cabo WAN) -->
          <path d="M 100 350 C 150 350, 170 350, 220 350" stroke="#34d399" stroke-width="3" fill="none" />

          <!-- 2. Linhas NethSecurity -> AP Sala (Y: 150) e AP Quarto (Y: 530) -->
          <path d="M 300 350 C 350 350, 370 150, 440 150" stroke="#34d399" stroke-width="2.5" fill="none" stroke-dasharray="4,4" />
          <path d="M 300 350 C 350 350, 370 530, 440 530" stroke="#34d399" stroke-width="2.5" fill="none" stroke-dasharray="4,4" />

          <!-- 3. Clientes da Sala (conectados ao AP Sala em X: 460, Y: 150) -->
          <g v-for="(client, index) in salaClients" :key="client.mac">
            <path 
              :d="`M 480 150 C 580 150, 600 ${40 + index * 54}, 700 ${40 + index * 54}`" 
              :stroke="!client.online ? '#1e293b' : (client.rx_speed_bps > 10000 ? '#38bdf8' : '#1f2e44')" 
              :stroke-width="client.online && client.rx_speed_bps > 10000 ? 2 : 1.2" 
              :stroke-dasharray="!client.online ? '4,4' : 'none'"
              fill="none" 
            />
            <g 
              :transform="`translate(700, ${40 + index * 54})`" 
              style="cursor: pointer;"
              :opacity="client.online ? 1 : 0.45"
              @click="emit('select-device', client)"
            >
              <circle r="15" fill="#17202e" :stroke="!client.online ? '#475569' : (client.rx_speed_bps > 10000 ? '#38bdf8' : '#222e40')" stroke-width="1.5" />
              <text text-anchor="middle" dy="5" font-size="12">{{ getDeviceEmoji(client.device_type) }}</text>
              <text x="24" y="2" :fill="client.online ? '#f8fafc' : '#94a3b8'" font-size="12" font-weight="600">
                {{ client.hostname }}
                <tspan v-if="!client.online" fill="#ef4444" font-size="10" font-weight="bold"> (Modo Avião / Offline)</tspan>
              </text>
              <text x="24" y="15" fill="#8e9cae" font-size="10" font-family="monospace">{{ client.ip }} • {{ client.link }}</text>
              
              <!-- Badge de Velocidade Coladinho -->
              <g v-if="client.online && client.rx_speed_bps > 0" transform="translate(24, 21)">
                <rect width="100" height="18" rx="4" fill="#192638" stroke="#38bdf8" stroke-width="1" />
                <text x="50" y="13" text-anchor="middle" fill="#38bdf8" font-size="10" font-weight="700" font-family="monospace">
                  ↓ {{ formatSpeed(client.rx_speed_bps) }}
                </text>
              </g>
            </g>
          </g>

          <!-- 4. Clientes do Quarto (conectados ao Roteador Quarto em X: 460, Y: 530) -->
          <g v-for="(client, index) in quartoClients" :key="client.mac">
            <!-- Se for o Desktop cabeado, linha verde contínua de GbE -->
            <path 
              :d="`M 480 530 C 580 530, 600 ${360 + index * 54}, 700 ${360 + index * 54}`" 
              :stroke="client.hostname.includes('Desktop') ? '#34d399' : (!client.online ? '#1e293b' : (client.rx_speed_bps > 10000 ? '#a855f7' : '#1f2e44'))" 
              :stroke-width="client.hostname.includes('Desktop') || (client.online && client.rx_speed_bps > 10000) ? 2 : 1.2" 
              :stroke-dasharray="!client.online ? '4,4' : 'none'"
              fill="none" 
            />
            <g 
              :transform="`translate(700, ${360 + index * 54})`" 
              style="cursor: pointer;"
              :opacity="client.online ? 1 : 0.45"
              @click="emit('select-device', client)"
            >
              <circle r="15" fill="#17202e" :stroke="client.hostname.includes('Desktop') ? '#34d399' : (!client.online ? '#475569' : (client.rx_speed_bps > 10000 ? '#a855f7' : '#222e40'))" stroke-width="1.5" />
              <text text-anchor="middle" dy="5" font-size="12">{{ getDeviceEmoji(client.device_type) }}</text>
              <text x="24" y="2" :fill="client.online ? '#f8fafc' : '#94a3b8'" font-size="12" font-weight="600">
                {{ client.hostname }}
                <tspan v-if="!client.online" fill="#ef4444" font-size="10" font-weight="bold"> (Offline)</tspan>
              </text>
              <text x="24" y="15" fill="#8e9cae" font-size="10" font-family="monospace">{{ client.ip }} • {{ client.link }}</text>
              
              <!-- Badge de Velocidade Coladinho -->
              <g v-if="client.online && client.rx_speed_bps > 0" transform="translate(24, 21)">
                <rect width="100" height="18" rx="4" fill="#192638" :stroke="client.hostname.includes('Desktop') ? '#34d399' : '#a855f7'" stroke-width="1" />
                <text x="50" y="13" text-anchor="middle" :fill="client.hostname.includes('Desktop') ? '#34d399' : '#c084fc'" font-size="10" font-weight="700" font-family="monospace">
                  ↓ {{ formatSpeed(client.rx_speed_bps) }}
                </text>
              </g>
            </g>
          </g>

          <!-- Nó 0: Internet (WAN) -->
          <g transform="translate(60, 350)">
            <circle r="36" fill="#131923" stroke="#34d399" stroke-width="2.5" />
            <text text-anchor="middle" dy="7" font-size="22">🌐</text>
            <text text-anchor="middle" dy="52" fill="#f8fafc" font-size="12" font-weight="700">Internet (WAN)</text>
            <text text-anchor="middle" dy="66" fill="#34d399" font-size="10" font-family="monospace">PPPoE Ativo</text>
          </g>

          <!-- Nó 1: NethSecurity Gateway Central -->
          <g transform="translate(260, 350)">
            <circle r="56" fill="url(#gwGlow)" />
            <circle r="38" fill="#131923" stroke="#0070f3" stroke-width="3" filter="url(#glow)" />
            <text text-anchor="middle" dy="8" font-size="24">🛡️</text>
            <text text-anchor="middle" dy="54" fill="#f8fafc" font-size="13" font-weight="700">NethSecurity Gateway</text>
            <text text-anchor="middle" dy="70" fill="#38bdf8" font-size="11" font-weight="600" font-family="monospace">192.168.16.1</text>
          </g>

          <!-- Nó AP Sala -->
          <g 
            transform="translate(460, 150)" 
            style="cursor: pointer;"
            @click="apSala && emit('select-device', apSala)"
          >
            <circle r="28" fill="#17202e" stroke="#38bdf8" stroke-width="2" />
            <text text-anchor="middle" dy="6" font-size="18">📡</text>
            <text text-anchor="middle" dy="44" fill="#f8fafc" font-size="12" font-weight="700">Roteador Sala</text>
            <text text-anchor="middle" dy="58" fill="#38bdf8" font-size="10" font-family="monospace">192.168.16.3</text>
          </g>

          <!-- Nó AP Quarto -->
          <g 
            transform="translate(460, 530)" 
            style="cursor: pointer;"
            @click="apQuarto && emit('select-device', apQuarto)"
          >
            <circle r="28" fill="#17202e" stroke="#a855f7" stroke-width="2" />
            <text text-anchor="middle" dy="6" font-size="18">📡</text>
            <text text-anchor="middle" dy="44" fill="#f8fafc" font-size="12" font-weight="700">Roteador Quarto</text>
            <text text-anchor="middle" dy="58" fill="#c084fc" font-size="10" font-family="monospace">192.168.16.2</text>
          </g>
        </g>
      </svg>
    </div>
  </div>
</template>
