<script setup>
import { ref } from 'vue';
import { ArrowDown, ArrowUp, Menu, User, KeyRound, LogOut, ChevronDown } from '@lucide/vue';
import { formatSpeed } from '../utils/format';
import { useAuth } from '../composables/useAuth';
import ChangePasswordModal from './ChangePasswordModal.vue';

defineProps({
  stats: {
    type: Object,
    required: true,
  },
  isConnected: {
    type: Boolean,
    default: false,
  },
});

const emit = defineEmits(['toggle-mobile-menu', 'toast']);

import { storeToRefs } from 'pinia';
import { useAuthStore } from '../stores/auth';

const authStore = useAuthStore();
const { currentUser } = storeToRefs(authStore);
const { logout } = authStore;
const isUserMenuOpen = ref(false);
const isPasswordModalOpen = ref(false);

function toggleUserMenu() {
  isUserMenuOpen.value = !isUserMenuOpen.value;
}

function openPasswordModal() {
  isUserMenuOpen.value = false;
  isPasswordModalOpen.value = true;
}

async function handleLogout() {
  isUserMenuOpen.value = false;
  await logout();
  window.location.reload();
}

function formatUptimePt(str) {
  if (!str || str === '--') return 'Ativo: --';
  let days = 0;
  let hours = 0;
  let mins = 0;

  const dayMatch = str.match(/(\d+)\s+day/i);
  if (dayMatch) {
    days = parseInt(dayMatch[1]);
  }

  const timeMatch = str.match(/up\s+(?:(\d+)\s+days?,\s+)?(\d+):(\d+)/i);
  if (timeMatch) {
    hours = parseInt(timeMatch[2] || 0);
    mins = parseInt(timeMatch[3] || 0);
  } else {
    const minMatch = str.match(/(\d+)\s+min/i);
    if (minMatch) {
      mins = parseInt(minMatch[1]);
    }
  }

  const parts = [];
  if (days > 0) parts.push(`${days} ${days === 1 ? 'dia' : 'dias'}`);
  if (hours > 0) parts.push(`${hours}h`);
  if (mins > 0 || (days === 0 && hours === 0)) parts.push(`${mins}m`);

  return `Ativo há: ${parts.join(', ')}`;
}
</script>

<template>
  <header class="top-header">
    <div style="display: flex; align-items: center; gap: 10px;">
      <!-- Botão Hambúrguer Mobile -->
      <button 
        class="mobile-menu-btn"
        @click="emit('toggle-mobile-menu')"
        title="Abrir Menu"
      >
        <Menu :size="20" />
      </button>

      <div class="header-title-box">
        <h1>NethSecurity Network</h1>
        <p class="hide-on-mobile">UniFi Network 11 Architecture • Linux Kernel Netfilter & conntrack</p>
      </div>
    </div>

    <div class="header-stats-group">
      <!-- WAN Live Rates (visível em tablet/desktop, em mobile fica nos cards) -->
      <div class="header-stat-pill hide-on-mobile" title="Taxa atual de Download e Upload">
        <span style="color: #38bdf8; display: flex; align-items: center; gap: 4px;">
          <ArrowDown :size="13" /> {{ formatSpeed(stats.wan_download_bps) }}
        </span>
        <span style="color: #56657a;">|</span>
        <span style="color: #34d399; display: flex; align-items: center; gap: 4px;">
          <ArrowUp :size="13" /> {{ formatSpeed(stats.wan_upload_bps) }}
        </span>
      </div>

      <!-- Gateway Status Indicator -->
      <div class="header-stat-pill hide-on-compact">
        <span class="pulse-dot" :style="{ backgroundColor: isConnected ? '#10b981' : '#ef4444' }"></span>
        <span>{{ stats.gateway_ip }}</span>
      </div>

      <!-- Uptime em Português -->
      <div class="header-stat-pill hide-on-mobile" style="color: #8e9cae; font-size: 11px;">
        {{ formatUptimePt(stats.uptime) }}
      </div>

      <!-- Menu do Usuário Logado & Segurança -->
      <div class="user-menu-wrapper">
        <button class="user-pill-btn" @click="toggleUserMenu" title="Opções de Segurança">
          <div class="user-avatar">
            <User :size="14" />
          </div>
          <span class="user-name">{{ currentUser || 'admin' }}</span>
          <ChevronDown :size="12" class="chevron" :class="{ open: isUserMenuOpen }" />
        </button>

        <div v-if="isUserMenuOpen" class="user-dropdown-menu" @click.stop>
          <div class="dropdown-header">
            <span class="text-xs text-gray-400">Autenticado como</span>
            <span class="font-semibold text-white">{{ currentUser || 'admin' }}</span>
          </div>
          <div class="dropdown-divider"></div>
          <button class="dropdown-item" @click="openPasswordModal">
            <KeyRound :size="14" class="text-cyan-400" />
            <span>Alterar Senha</span>
          </button>
          <button class="dropdown-item logout" @click="handleLogout">
            <LogOut :size="14" class="text-red-400" />
            <span>Sair do Painel</span>
          </button>
        </div>
      </div>
    </div>

    <!-- Modal de Alteração de Senha -->
    <ChangePasswordModal
      :is-open="isPasswordModalOpen"
      @close="isPasswordModalOpen = false"
      @toast="(msg) => emit('toast', msg)"
    />
  </header>
</template>

<style scoped>
.user-menu-wrapper {
  position: relative;
  display: inline-flex;
}

.user-pill-btn {
  display: flex;
  align-items: center;
  gap: 6px;
  background: rgba(30, 41, 59, 0.7);
  border: 1px solid rgba(255, 255, 255, 0.1);
  padding: 4px 10px 4px 6px;
  border-radius: 9999px;
  color: #e2e8f0;
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.15s ease;
}

.user-pill-btn:hover {
  background: rgba(51, 65, 85, 0.9);
  border-color: rgba(6, 182, 212, 0.4);
}

.user-avatar {
  width: 22px;
  height: 22px;
  border-radius: 50%;
  background: linear-gradient(135deg, #06b6d4, #2563eb);
  color: white;
  display: flex;
  align-items: center;
  justify-content: center;
}

.user-name {
  max-width: 80px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.chevron {
  transition: transform 0.2s ease;
  color: #94a3b8;
}

.chevron.open {
  transform: rotate(180deg);
}

.user-dropdown-menu {
  position: absolute;
  top: calc(100% + 8px);
  right: 0;
  width: 190px;
  background: #111827;
  border: 1px solid rgba(255, 255, 255, 0.12);
  border-radius: 0.75rem;
  box-shadow: 0 15px 30px -5px rgba(0, 0, 0, 0.6);
  padding: 6px;
  z-index: 1000;
  animation: fadeIn 0.15s ease-out;
}

@keyframes fadeIn {
  from { opacity: 0; transform: translateY(-4px); }
  to { opacity: 1; transform: translateY(0); }
}

.dropdown-header {
  padding: 8px 10px;
  display: flex;
  flex-direction: column;
  gap: 2px;
  font-size: 11px;
}

.dropdown-divider {
  height: 1px;
  background: rgba(255, 255, 255, 0.08);
  margin: 4px 0;
}

.dropdown-item {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 10px;
  border: none;
  background: transparent;
  color: #cbd5e1;
  font-size: 12px;
  border-radius: 0.375rem;
  cursor: pointer;
  text-align: left;
  transition: all 0.12s ease;
}

.dropdown-item:hover {
  background: rgba(255, 255, 255, 0.08);
  color: #fff;
}

.dropdown-item.logout:hover {
  background: rgba(239, 68, 68, 0.15);
  color: #fca5a5;
}
</style>
