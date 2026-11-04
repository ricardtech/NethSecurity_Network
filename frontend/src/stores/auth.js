import { defineStore } from 'pinia';
import { ref } from 'vue';
import * as v from 'valibot';

// Schemas de validação usando Valibot (~1KB)
export const LoginSchema = v.object({
  username: v.pipe(
    v.string('Usuário é obrigatório'),
    v.minLength(1, 'Digite o nome de usuário')
  ),
  password: v.pipe(
    v.string('Senha é obrigatória'),
    v.minLength(1, 'Digite sua senha')
  ),
});

export const ChangePasswordSchema = v.pipe(
  v.object({
    currentPassword: v.pipe(
      v.string('Senha atual obrigatória'),
      v.minLength(1, 'Digite a senha atual')
    ),
    newPassword: v.pipe(
      v.string('Nova senha obrigatória'),
      v.minLength(4, 'A nova senha deve ter no mínimo 4 caracteres')
    ),
    confirmPassword: v.string('Confirmação obrigatória'),
  }),
  v.check((data) => data.newPassword === data.confirmPassword, 'A confirmação de senha não confere')
);

export const useAuthStore = defineStore('auth', () => {
  const token = ref(localStorage.getItem('nethsecurity_token') || '');
  const isAuthenticated = ref(!!localStorage.getItem('nethsecurity_token'));
  const currentUser = ref(localStorage.getItem('nethsecurity_user') || '');
  const isCheckingAuth = ref(!!localStorage.getItem('nethsecurity_token'));

  function getAuthHeaders(extraHeaders = {}) {
    const headers = { ...extraHeaders };
    if (token.value) {
      headers['Authorization'] = `Bearer ${token.value}`;
    }
    return headers;
  }

  async function checkAuth() {
    isCheckingAuth.value = true;
    try {
      const res = await fetch('/api/auth/status', {
        headers: getAuthHeaders(),
      });
      if (res.ok) {
        const data = await res.json();
        isAuthenticated.value = !!data.authenticated;
        currentUser.value = data.username || '';
        if (!data.authenticated) {
          token.value = '';
          localStorage.removeItem('nethsecurity_token');
        }
      } else {
        isAuthenticated.value = false;
        currentUser.value = '';
        token.value = '';
        localStorage.removeItem('nethsecurity_token');
      }
    } catch (e) {
      console.warn('Erro ao checar auth:', e);
      isAuthenticated.value = false;
    } finally {
      isCheckingAuth.value = false;
    }
    return isAuthenticated.value;
  }

  async function login(username, password) {
    // Validação com Valibot
    const result = v.safeParse(LoginSchema, { username, password });
    if (!result.success) {
      const firstIssue = result.issues[0]?.message || 'Dados inválidos';
      return { success: false, message: firstIssue };
    }

    try {
      const res = await fetch('/api/auth/login', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ username, password }),
      });
      const data = await res.json();
      if (res.ok && data.success) {
        token.value = data.token || '';
        if (data.token) {
          localStorage.setItem('nethsecurity_token', data.token);
        }
        isAuthenticated.value = true;
        currentUser.value = data.username || username;
        if (currentUser.value) {
          localStorage.setItem('nethsecurity_user', currentUser.value);
        }
        return { success: true };
      } else {
        return { success: false, message: data.message || 'Credenciais inválidas' };
      }
    } catch (e) {
      return { success: false, message: 'Falha de comunicação com o firewall' };
    }
  }

  async function logout() {
    try {
      await fetch('/api/auth/logout', {
        method: 'POST',
        headers: getAuthHeaders(),
      });
    } catch (e) {
      console.error(e);
    } finally {
      token.value = '';
      localStorage.removeItem('nethsecurity_token');
      localStorage.removeItem('nethsecurity_user');
      isAuthenticated.value = false;
      currentUser.value = '';
    }
  }

  async function changePassword(currentPassword, newPassword, confirmPassword) {
    // Validação com Valibot
    const result = v.safeParse(ChangePasswordSchema, {
      currentPassword,
      newPassword,
      confirmPassword,
    });
    if (!result.success) {
      const firstIssue = result.issues[0]?.message || 'Dados inválidos';
      return { success: false, message: firstIssue };
    }

    try {
      const res = await fetch('/api/auth/change-password', {
        method: 'POST',
        headers: getAuthHeaders({ 'Content-Type': 'application/json' }),
        body: JSON.stringify({
          current_password: currentPassword,
          new_password: newPassword,
        }),
      });
      const data = await res.json();
      if (res.ok && data.success) {
        return { success: true, message: data.message };
      } else {
        return { success: false, message: data.message || 'Erro ao alterar senha' };
      }
    } catch (e) {
      return { success: false, message: 'Erro de comunicação ao salvar nova senha' };
    }
  }

  return {
    token,
    isAuthenticated,
    currentUser,
    isCheckingAuth,
    getAuthHeaders,
    checkAuth,
    login,
    logout,
    changePassword,
  };
});
