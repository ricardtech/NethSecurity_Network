<script setup>
import { ref } from 'vue';
import { KeyRound, X, Check, AlertCircle } from '@lucide/vue';
import { useAuth } from '../composables/useAuth';

const props = defineProps({
  isOpen: Boolean,
});

const emit = defineEmits(['close', 'toast']);

const { changePassword, currentUser } = useAuth();

const currentPassword = ref('');
const newPassword = ref('');
const confirmPassword = ref('');
const isSubmitting = ref(false);
const errorMsg = ref('');

function closeModal() {
  currentPassword.value = '';
  newPassword.value = '';
  confirmPassword.value = '';
  errorMsg.value = '';
  emit('close');
}

async function handleSave() {
  if (!currentPassword.value) {
    errorMsg.value = 'Digite a senha atual';
    return;
  }
  if (!newPassword.value || newPassword.value.length < 4) {
    errorMsg.value = 'A nova senha deve ter no mínimo 4 caracteres';
    return;
  }
  if (newPassword.value !== confirmPassword.value) {
    errorMsg.value = 'A confirmação de senha não confere';
    return;
  }

  isSubmitting.value = true;
  errorMsg.value = '';

  const res = await changePassword(currentPassword.value, newPassword.value, confirmPassword.value);
  isSubmitting.value = false;

  if (res.success) {
    emit('toast', 'Senha atualizada com sucesso no arquivo do firewall!');
    closeModal();
  } else {
    errorMsg.value = res.message;
  }
}
</script>

<template>
  <div v-if="isOpen" class="modal-backdrop" @click.self="closeModal">
    <div class="modal-card">
      <div class="modal-header">
        <div class="modal-title-box">
          <KeyRound class="w-5 h-5 text-cyan-400" />
          <h3>Alterar Senha do Administrador</h3>
        </div>
        <button class="modal-close-btn" @click="closeModal">
          <X class="w-4 h-4" />
        </button>
      </div>

      <form @submit.prevent="handleSave" class="modal-body">
        <p class="modal-desc">
          Alterando credencial do usuário <strong>{{ currentUser || 'admin' }}</strong> salva em <code>/etc/nethsecurity_network.conf</code>.
        </p>

        <div v-if="errorMsg" class="modal-error">
          <AlertCircle class="w-4 h-4 shrink-0" />
          <span>{{ errorMsg }}</span>
        </div>

        <div class="form-field">
          <label>Senha Atual</label>
          <input
            v-model="currentPassword"
            type="password"
            placeholder="Digite a senha atual"
            required
            autocomplete="current-password"
          />
        </div>

        <div class="form-field">
          <label>Nova Senha</label>
          <input
            v-model="newPassword"
            type="password"
            placeholder="Mínimo 4 caracteres"
            required
            autocomplete="new-password"
          />
        </div>

        <div class="form-field">
          <label>Confirmar Nova Senha</label>
          <input
            v-model="confirmPassword"
            type="password"
            placeholder="Repita a nova senha"
            required
            autocomplete="new-password"
          />
        </div>

        <div class="modal-actions">
          <button type="button" class="btn-cancel" @click="closeModal" :disabled="isSubmitting">
            Cancelar
          </button>
          <button type="submit" class="btn-save" :disabled="isSubmitting">
            <span v-if="isSubmitting">Salvando...</span>
            <span v-else class="flex items-center gap-1.5">
              <Check class="w-4 h-4" /> Salvar Senha
            </span>
          </button>
        </div>
      </form>
    </div>
  </div>
</template>

<style scoped>
.modal-backdrop {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.75);
  backdrop-filter: blur(8px);
  -webkit-backdrop-filter: blur(8px);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 10000;
  padding: 1rem;
}

.modal-card {
  width: 100%;
  max-width: 440px;
  background: #111827;
  border: 1px solid rgba(255, 255, 255, 0.12);
  border-radius: 1rem;
  box-shadow: 0 25px 50px -12px rgba(0, 0, 0, 0.7);
  overflow: hidden;
  animation: popIn 0.2s cubic-bezier(0.16, 1, 0.3, 1);
}

@keyframes popIn {
  from { opacity: 0; transform: scale(0.95); }
  to { opacity: 1; transform: scale(1); }
}

.modal-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 1.25rem 1.5rem;
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}

.modal-title-box {
  display: flex;
  align-items: center;
  gap: 0.65rem;
}

.modal-title-box h3 {
  font-size: 1.05rem;
  font-weight: 600;
  color: #f3f4f6;
  margin: 0;
}

.modal-close-btn {
  background: transparent;
  border: none;
  color: #9ca3af;
  cursor: pointer;
  padding: 0.35rem;
  border-radius: 0.375rem;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.15s;
}

.modal-close-btn:hover {
  color: #fff;
  background: rgba(255, 255, 255, 0.1);
}

.modal-body {
  padding: 1.5rem;
  display: flex;
  flex-direction: column;
  gap: 1.15rem;
}

.modal-desc {
  font-size: 0.8125rem;
  color: #9ca3af;
  margin: 0 0 0.5rem 0;
  line-height: 1.4;
}

.modal-desc code {
  background: rgba(255, 255, 255, 0.08);
  padding: 0.15rem 0.35rem;
  border-radius: 0.25rem;
  color: #38bdf8;
  font-family: monospace;
}

.modal-error {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.65rem 0.85rem;
  border-radius: 0.5rem;
  background: rgba(239, 68, 68, 0.15);
  border: 1px solid rgba(239, 68, 68, 0.3);
  color: #fca5a5;
  font-size: 0.8125rem;
}

.form-field {
  display: flex;
  flex-direction: column;
  gap: 0.4rem;
}

.form-field label {
  font-size: 0.75rem;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.05em;
  color: #cbd5e1;
}

.form-field input {
  height: 40px;
  padding: 0 0.85rem;
  background: rgba(15, 23, 42, 0.8);
  border: 1px solid rgba(75, 85, 99, 0.5);
  border-radius: 0.5rem;
  color: #f8fafc;
  font-size: 0.9rem;
  outline: none;
  transition: all 0.15s;
}

.form-field input:focus {
  border-color: #06b6d4;
  box-shadow: 0 0 0 2px rgba(6, 182, 212, 0.25);
}

.modal-actions {
  display: flex;
  justify-content: flex-end;
  gap: 0.75rem;
  margin-top: 0.75rem;
}

.btn-cancel {
  padding: 0.55rem 1rem;
  background: transparent;
  border: 1px solid rgba(255, 255, 255, 0.15);
  border-radius: 0.5rem;
  color: #cbd5e1;
  font-size: 0.875rem;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.15s;
}

.btn-cancel:hover {
  background: rgba(255, 255, 255, 0.05);
  color: #fff;
}

.btn-save {
  padding: 0.55rem 1.25rem;
  background: linear-gradient(135deg, #06b6d4, #2563eb);
  border: none;
  border-radius: 0.5rem;
  color: #fff;
  font-size: 0.875rem;
  font-weight: 600;
  cursor: pointer;
  transition: all 0.15s;
}

.btn-save:hover:not(:disabled) {
  opacity: 0.92;
}

.btn-save:disabled, .btn-cancel:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}
</style>
