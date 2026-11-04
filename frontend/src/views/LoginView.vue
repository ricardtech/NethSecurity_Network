<script setup>
import { ref } from 'vue';
import { Shield, Lock, User, Eye, EyeOff, AlertCircle, ArrowRight } from '@lucide/vue';
import { useAuth } from '../composables/useAuth';

const emit = defineEmits(['login-success']);

const { login } = useAuth();

const username = ref('admin');
const password = ref('');
const showPassword = ref(false);
const isLoading = ref(false);
const errorMessage = ref('');

async function handleSubmit() {
  if (!username.value.trim() || !password.value) {
    errorMessage.value = 'Preencha usuário e senha';
    return;
  }

  isLoading.value = true;
  errorMessage.value = '';

  const res = await login(username.value.trim(), password.value);
  isLoading.value = false;

  if (res.success) {
    emit('login-success');
  } else {
    errorMessage.value = res.message || 'Credenciais inválidas';
  }
}
</script>

<template>
  <div class="login-wrapper">
    <div class="login-bg-glow glow-1"></div>
    <div class="login-bg-glow glow-2"></div>

    <div class="login-card">
      <div class="login-header">
        <div class="login-icon-badge">
          <Shield class="w-8 h-8 text-cyan-400" />
        </div>
        <h1 class="login-title">NethSecurity Network</h1>
        <p class="login-subtitle">Acesso Seguro ao Firewall & Telemetria</p>
      </div>

      <form @submit.prevent="handleSubmit" class="login-form">
        <div v-if="errorMessage" class="error-banner">
          <AlertCircle class="w-5 h-5 shrink-0" />
          <span>{{ errorMessage }}</span>
        </div>

        <div class="form-group">
          <label for="username">Usuário</label>
          <div class="input-container">
            <User class="input-icon" />
            <input
              id="username"
              v-model="username"
              type="text"
              placeholder="Ex: admin"
              required
              autocomplete="username"
              autofocus
            />
          </div>
        </div>

        <div class="form-group">
          <label for="password">Senha</label>
          <div class="input-container">
            <Lock class="input-icon" />
            <input
              id="password"
              v-model="password"
              :type="showPassword ? 'text' : 'password'"
              placeholder="Digite a senha"
              required
              autocomplete="current-password"
            />
            <button
              type="button"
              class="password-toggle-btn"
              @click="showPassword = !showPassword"
              tabindex="-1"
            >
              <EyeOff v-if="showPassword" class="w-4 h-4" />
              <Eye v-else class="w-4 h-4" />
            </button>
          </div>
        </div>

        <button type="submit" class="login-submit-btn" :disabled="isLoading">
          <span v-if="isLoading" class="spinner"></span>
          <span v-else class="btn-text">
            <span>Entrar no Painel</span>
            <ArrowRight class="w-4 h-4" />
          </span>
        </button>
      </form>

      <div class="login-footer">
        <span class="security-tag">🔒 Conexão Criptografada • RicardTech</span>
      </div>
    </div>
  </div>
</template>

<style scoped>
.login-wrapper {
  position: fixed;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  background-color: #0b0f19;
  background-image: 
    radial-gradient(at 0% 0%, rgba(6, 182, 212, 0.12) 0px, transparent 50%),
    radial-gradient(at 100% 100%, rgba(59, 130, 246, 0.10) 0px, transparent 50%);
  padding: 1.5rem;
  z-index: 9999;
  overflow: hidden;
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
}

.login-bg-glow {
  position: absolute;
  width: 450px;
  height: 450px;
  border-radius: 50%;
  filter: blur(100px);
  opacity: 0.15;
  pointer-events: none;
}
.glow-1 {
  top: -10%;
  left: -10%;
  background: #06b6d4;
}
.glow-2 {
  bottom: -10%;
  right: -10%;
  background: #3b82f6;
}

.login-card {
  position: relative;
  width: 100%;
  max-width: 420px;
  background: rgba(17, 24, 39, 0.85);
  backdrop-filter: blur(20px);
  -webkit-backdrop-filter: blur(20px);
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 1.25rem;
  padding: 2.25rem 2rem;
  box-shadow: 0 25px 50px -12px rgba(0, 0, 0, 0.6);
  z-index: 10;
  animation: fadeInScale 0.3s cubic-bezier(0.16, 1, 0.3, 1);
}

@keyframes fadeInScale {
  from {
    opacity: 0;
    transform: scale(0.96) translateY(8px);
  }
  to {
    opacity: 1;
    transform: scale(1) translateY(0);
  }
}

.login-header {
  text-align: center;
  margin-bottom: 2rem;
}

.login-icon-badge {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 64px;
  height: 64px;
  border-radius: 1.25rem;
  background: linear-gradient(135deg, rgba(6, 182, 212, 0.2), rgba(59, 130, 246, 0.2));
  border: 1px solid rgba(6, 182, 212, 0.35);
  margin-bottom: 1rem;
  box-shadow: 0 8px 24px -4px rgba(6, 182, 212, 0.3);
}

.login-title {
  font-size: 1.5rem;
  font-weight: 700;
  color: #f3f4f6;
  letter-spacing: -0.025em;
  margin: 0 0 0.35rem 0;
}

.login-subtitle {
  font-size: 0.875rem;
  color: #9ca3af;
  margin: 0;
}

.login-form {
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
}

.error-banner {
  display: flex;
  align-items: center;
  gap: 0.65rem;
  padding: 0.75rem 1rem;
  border-radius: 0.75rem;
  background: rgba(239, 68, 68, 0.15);
  border: 1px solid rgba(239, 68, 68, 0.3);
  color: #fca5a5;
  font-size: 0.875rem;
}

.form-group {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.form-group label {
  font-size: 0.8125rem;
  font-weight: 600;
  color: #d1d5db;
  text-transform: uppercase;
  letter-spacing: 0.05em;
}

.input-container {
  position: relative;
  display: flex;
  align-items: center;
}

.input-icon {
  position: absolute;
  left: 1rem;
  width: 1.125rem;
  height: 1.125rem;
  color: #6b7280;
  pointer-events: none;
  transition: color 0.2s;
}

.input-container input {
  width: 100%;
  height: 48px;
  padding: 0 2.75rem 0 2.75rem;
  background: rgba(15, 23, 42, 0.8);
  border: 1px solid rgba(75, 85, 99, 0.4);
  border-radius: 0.75rem;
  color: #f9fafb;
  font-size: 0.95rem;
  transition: all 0.2s ease;
  outline: none;
}

.input-container input:focus {
  border-color: #06b6d4;
  background: rgba(15, 23, 42, 0.95);
  box-shadow: 0 0 0 3px rgba(6, 182, 212, 0.2);
}

.input-container:focus-within .input-icon {
  color: #06b6d4;
}

.password-toggle-btn {
  position: absolute;
  right: 0.75rem;
  background: transparent;
  border: none;
  color: #9ca3af;
  cursor: pointer;
  padding: 0.4rem;
  border-radius: 0.375rem;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: color 0.15s;
}

.password-toggle-btn:hover {
  color: #f3f4f6;
}

.login-submit-btn {
  height: 48px;
  margin-top: 0.5rem;
  border: none;
  border-radius: 0.75rem;
  background: linear-gradient(135deg, #06b6d4, #2563eb);
  color: #ffffff;
  font-size: 0.95rem;
  font-weight: 600;
  cursor: pointer;
  box-shadow: 0 10px 20px -5px rgba(6, 182, 212, 0.35);
  transition: all 0.2s cubic-bezier(0.16, 1, 0.3, 1);
  display: flex;
  align-items: center;
  justify-content: center;
}

.login-submit-btn:hover:not(:disabled) {
  opacity: 0.95;
  transform: translateY(-1px);
  box-shadow: 0 12px 24px -5px rgba(6, 182, 212, 0.45);
}

.login-submit-btn:active:not(:disabled) {
  transform: translateY(0);
}

.login-submit-btn:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

.btn-text {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
}

.spinner {
  width: 20px;
  height: 20px;
  border: 2px solid rgba(255, 255, 255, 0.3);
  border-top-color: #ffffff;
  border-radius: 50%;
  animation: spin 0.8s linear infinite;
}

@keyframes spin {
  to { transform: rotate(360deg); }
}

.login-footer {
  margin-top: 1.75rem;
  text-align: center;
  border-top: 1px solid rgba(255, 255, 255, 0.06);
  padding-top: 1.25rem;
}

.security-tag {
  font-size: 0.75rem;
  color: #6b7280;
  letter-spacing: 0.025em;
}
</style>
