<script setup>
import { ref, onMounted } from 'vue';
import { 
  LayoutDashboard, 
  Activity, 
  Laptop, 
  Network, 
  ShieldAlert,
  Shield
} from '@lucide/vue';
import { useAuth } from './composables/useAuth';
import { useNetworkData } from './composables/useNetworkData';
import Sidebar from './components/Sidebar.vue';
import TopNav from './components/TopNav.vue';
import DeviceDrawer from './components/DeviceDrawer.vue';

import DashboardView from './views/DashboardView.vue';
import LiveFlowsView from './views/LiveFlowsView.vue';
import DevicesView from './views/DevicesView.vue';
import TopologyView from './views/TopologyView.vue';
import ThreatManagementView from './views/ThreatManagementView.vue';
import FirewallView from './views/FirewallView.vue';
import LoginView from './views/LoginView.vue';

const validTabs = ['dashboard', 'liveflows', 'devices', 'topology', 'threats', 'firewall'];

function getInitialView() {
  const hash = window.location.hash.replace('#', '');
  if (validTabs.includes(hash)) return hash;
  const saved = localStorage.getItem('unifi_current_view');
  if (saved && validTabs.includes(saved)) return saved;
  return 'dashboard';
}

const currentView = ref(getInitialView());
const isMobileMenuOpen = ref(false);
const toastMessage = ref('');
const isToastVisible = ref(false);

import { storeToRefs } from 'pinia';
import { useAuthStore } from './stores/auth';
import { useNetworkStore } from './stores/network';

const authStore = useAuthStore();
const netStore = useNetworkStore();

const { isAuthenticated, isCheckingAuth } = storeToRefs(authStore);
const { stats, flows, devices, isConnected, selectedDevice } = storeToRefs(netStore);
const { checkAuth } = authStore;
const { connect, dropFlow, toggleBlock } = netStore;

function setView(v) {
  if (validTabs.includes(v)) {
    currentView.value = v;
    localStorage.setItem('unifi_current_view', v);
    window.location.hash = v;
  }
}

onMounted(async () => {
  // Se já houver token persistido, conecta e carrega os dados imediatamente sem esperar
  if (authStore.token) {
    connect();
  }

  const authed = await checkAuth();
  if (authed) {
    connect();
  }

  // Sincroniza navegação via hash
  window.addEventListener('hashchange', () => {
    const h = window.location.hash.replace('#', '');
    if (validTabs.includes(h)) {
      currentView.value = h;
    }
  });

  // Registro de Service Worker para PWA se suportado
  if ('serviceWorker' in navigator) {
    navigator.serviceWorker.register('/sw.js').catch(() => {});
  }
});

function handleLoginSuccess() {
  connect();
  showToast('Bem-vindo ao painel NethSecurity!');
}

function showToast(msg) {
  toastMessage.value = msg;
  isToastVisible.value = true;
  setTimeout(() => {
    isToastVisible.value = false;
  }, 3500);
}

async function handleDropFlow(flowId) {
  const res = await dropFlow(flowId);
  showToast(res?.message || 'Conexão encerrada com sucesso no kernel!');
}

async function handleToggleBlock(ip, block) {
  const res = await toggleBlock(ip, block);
  showToast(res?.message || 'Regra de bloqueio aplicada no firewall!');
}

function handleSelectDevice(device) {
  selectedDevice.value = device;
}
</script>

<template>
  <!-- Loading state enquanto verifica sessão -->
  <div v-if="isCheckingAuth" class="auth-loading-screen">
    <div class="auth-loading-spinner">
      <Shield class="w-10 h-10 text-cyan-400 animate-pulse" />
      <span>Carregando NethSecurity...</span>
    </div>
  </div>

  <!-- Tela de Login se não estiver autenticado -->
  <LoginView 
    v-else-if="!isAuthenticated" 
    @login-success="handleLoginSuccess" 
  />

  <!-- Painel Completo do NethSecurity Network -->
  <div v-else class="app-layout">
    <!-- Barra Lateral Estilo UniFi Network (com suporte a Gaveta Mobile) -->
    <Sidebar 
      :current-view="currentView" 
      :flows-count="flows.length"
      :devices-count="devices.length"
      :is-mobile-open="isMobileMenuOpen"
      @change-view="setView" 
      @close-mobile="isMobileMenuOpen = false"
    />

    <!-- Área Principal de Conteúdo -->
    <div class="main-viewport">
      <TopNav 
        :stats="stats" 
        :is-connected="isConnected" 
        @toggle-mobile-menu="isMobileMenuOpen = !isMobileMenuOpen"
        @toast="showToast"
      />

      <main class="content-area">
        <DashboardView 
          v-if="currentView === 'dashboard'" 
          :stats="stats" 
          :devices="devices" 
          :flows="flows"
          @select-device="handleSelectDevice"
          @switch-tab="setView"
        />

        <LiveFlowsView 
          v-else-if="currentView === 'liveflows'" 
          :flows="flows"
          @drop-flow="handleDropFlow"
        />

        <DevicesView 
          v-else-if="currentView === 'devices'" 
          :devices="devices"
          @select-device="handleSelectDevice"
          @toggle-block="handleToggleBlock"
        />

        <TopologyView 
          v-else-if="currentView === 'topology'" 
          :devices="devices"
          :stats="stats"
          @select-device="handleSelectDevice"
        />

        <ThreatManagementView 
          v-else-if="currentView === 'threats'" 
        />

        <FirewallView 
          v-else-if="currentView === 'firewall'" 
        />
      </main>

      <!-- Barra de Navegação Inferior Móvel (Estilo Apple HIG / PWA Mobile) -->
      <nav class="mobile-bottom-nav">
        <button 
          class="mobile-bottom-nav-item" 
          :class="{ active: currentView === 'dashboard' }"
          @click="setView('dashboard')"
        >
          <LayoutDashboard :size="19" />
          <span>Início</span>
        </button>

        <button 
          class="mobile-bottom-nav-item" 
          :class="{ active: currentView === 'liveflows' }"
          @click="setView('liveflows')"
        >
          <Activity :size="19" />
          <span>Fluxos</span>
        </button>

        <button 
          class="mobile-bottom-nav-item" 
          :class="{ active: currentView === 'devices' }"
          @click="setView('devices')"
        >
          <Laptop :size="19" />
          <span>Clientes</span>
        </button>

        <button 
          class="mobile-bottom-nav-item" 
          :class="{ active: currentView === 'topology' }"
          @click="setView('topology')"
        >
          <Network :size="19" />
          <span>Topologia</span>
        </button>

        <button 
          class="mobile-bottom-nav-item" 
          :class="{ active: currentView === 'threats' }"
          @click="setView('threats')"
        >
          <ShieldAlert :size="19" />
          <span>Segurança</span>
        </button>
      </nav>
    </div>

    <!-- Gaveta Lateral Direita do Dispositivo (Estilo UniFi) -->
    <DeviceDrawer 
      :device="selectedDevice"
      :flows="flows"
      @close="selectedDevice = null"
      @toggle-block="handleToggleBlock"
    />

    <!-- Toast Notification -->
    <div 
      style="position: fixed; bottom: 24px; right: 24px; background: #17202e; border: 1px solid #0070f3; color: #fff; padding: 12px 20px; border-radius: 8px; font-size: 13px; box-shadow: 0 8px 24px rgba(0,0,0,0.6); transition: all 0.3s; z-index: 2000;"
      :style="{ opacity: isToastVisible ? 1 : 0, transform: isToastVisible ? 'translateY(0)' : 'translateY(20px)', pointerEvents: isToastVisible ? 'auto' : 'none' }"
    >
      {{ toastMessage }}
    </div>
  </div>
</template>

<style>
.auth-loading-screen {
  position: fixed;
  inset: 0;
  background-color: #0b0f19;
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 99999;
}

.auth-loading-spinner {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 1rem;
  color: #94a3b8;
  font-size: 0.95rem;
  font-weight: 500;
}
</style>
