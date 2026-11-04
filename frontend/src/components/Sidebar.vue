<script setup>
import { ref, onMounted } from 'vue';
import { 
  LayoutDashboard, 
  Activity, 
  Laptop, 
  Network, 
  ShieldCheck,
  ShieldAlert,
  ChevronLeft,
  ChevronRight
} from '@lucide/vue';

defineProps({
  currentView: {
    type: String,
    required: true,
  },
  flowsCount: {
    type: Number,
    default: 0,
  },
  devicesCount: {
    type: Number,
    default: 0,
  },
  isMobileOpen: {
    type: Boolean,
    default: false,
  },
});

const emit = defineEmits(['change-view', 'close-mobile']);
const collapsed = ref(false);

onMounted(() => {
  const saved = localStorage.getItem('unifi_sidebar_collapsed');
  if (saved !== null) {
    collapsed.value = saved === 'true';
  }
});

const toggleCollapse = () => {
  collapsed.value = !collapsed.value;
  localStorage.setItem('unifi_sidebar_collapsed', collapsed.value.toString());
};

function selectTab(view) {
  emit('change-view', view);
  emit('close-mobile');
}
</script>

<template>
  <!-- Overlay de fundo para celular -->
  <div 
    v-if="isMobileOpen" 
    class="mobile-sidebar-overlay"
    @click="emit('close-mobile')"
  ></div>

  <aside 
    class="unifi-sidebar" 
    :class="{ 
      'is-collapsed': collapsed && !isMobileOpen,
      'is-mobile-open': isMobileOpen 
    }"
  >
    <div class="sidebar-header">
      <div class="sidebar-logo" title="NethSecurity Network">
        <ShieldCheck :size="24" stroke-width="2.5" />
      </div>
      <div v-if="!collapsed || isMobileOpen" class="sidebar-brand">
        <strong>NethSecurity</strong>
        <span>Network 11</span>
      </div>

      <!-- Botão Fechar em Mobile -->
      <button 
        v-if="isMobileOpen"
        class="mobile-close-btn"
        @click="emit('close-mobile')"
        title="Fechar Menu"
      >
        ✕
      </button>
    </div>

    <nav class="sidebar-nav">
      <button 
        class="sidebar-item" 
        :class="{ active: currentView === 'dashboard' }"
        @click="selectTab('dashboard')"
        :title="collapsed && !isMobileOpen ? 'Visão Geral' : ''"
      >
        <LayoutDashboard :size="20" />
        <span v-if="!collapsed || isMobileOpen">Visão Geral</span>
      </button>

      <button 
        class="sidebar-item" 
        :class="{ active: currentView === 'liveflows' }"
        @click="selectTab('liveflows')"
        :title="collapsed && !isMobileOpen ? 'Live Flows' : ''"
      >
        <Activity :size="20" />
        <span v-if="!collapsed || isMobileOpen">Live Flows</span>
        <span v-if="flowsCount > 0 && (!collapsed || isMobileOpen)" class="sidebar-badge">{{ flowsCount }}</span>
      </button>

      <button 
        class="sidebar-item" 
        :class="{ active: currentView === 'devices' }"
        @click="selectTab('devices')"
        :title="collapsed && !isMobileOpen ? 'Dispositivos' : ''"
      >
        <Laptop :size="20" />
        <span v-if="!collapsed || isMobileOpen">Dispositivos</span>
        <span v-if="devicesCount > 0 && (!collapsed || isMobileOpen)" class="sidebar-badge" style="background: #273546;">{{ devicesCount }}</span>
      </button>

      <button 
        class="sidebar-item" 
        :class="{ active: currentView === 'topology' }"
        @click="selectTab('topology')"
        :title="collapsed && !isMobileOpen ? 'Topologia' : ''"
      >
        <Network :size="20" />
        <span v-if="!collapsed || isMobileOpen">Topologia</span>
      </button>

      <button 
        class="sidebar-item" 
        :class="{ active: currentView === 'threats' }"
        @click="selectTab('threats')"
        :title="collapsed && !isMobileOpen ? 'Threat Management' : ''"
      >
        <ShieldAlert :size="20" />
        <span v-if="!collapsed || isMobileOpen">Threat Management</span>
      </button>

      <button 
        class="sidebar-item" 
        :class="{ active: currentView === 'firewall' }"
        @click="selectTab('firewall')"
        :title="collapsed && !isMobileOpen ? 'Firewall & Zonas' : ''"
      >
        <ShieldCheck :size="20" />
        <span v-if="!collapsed || isMobileOpen">Firewall & Zonas</span>
      </button>
    </nav>

    <div class="sidebar-footer">
      <button class="collapse-btn" @click="toggleCollapse" :title="collapsed ? 'Expandir Menu' : 'Recolher Menu'">
        <ChevronRight v-if="collapsed" :size="18" />
        <template v-else>
          <ChevronLeft :size="18" />
          <span style="font-size: 12px; font-weight: 500;">Recolher Menu</span>
        </template>
      </button>
    </div>
  </aside>
</template>

