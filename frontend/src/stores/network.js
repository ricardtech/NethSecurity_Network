import { defineStore } from 'pinia';
import { ref } from 'vue';
import { useAuthStore } from './auth';

function loadCached(key, fallback) {
  try {
    const saved = localStorage.getItem(key);
    return saved ? JSON.parse(saved) : fallback;
  } catch {
    return fallback;
  }
}

export const useNetworkStore = defineStore('network', () => {
  const authStore = useAuthStore();

  const defaultStats = {
    hostname: 'home.ricardtech.top',
    gateway_ip: '127.0.0.1',
    uptime: 'Carregando...',
    wan_download_bps: 0,
    wan_upload_bps: 0,
    monthly_download_bytes: 0,
    monthly_upload_bytes: 0,
    current_month_name: 'Outubro',
    total_active_flows: 0,
    total_devices_online: 0,
    total_devices_registered: 0,
    total_blocked_today: 0,
    cpu_usage_pct: 0,
    cpu_cores: 4,
    memory_used_mb: 840,
    memory_total_mb: 7800,
    memory_used_pct: 11.7,
    disk_used_gb: 4.3,
    disk_total_gb: 110.5,
    disk_free_gb: 106.2,
    disk_used_pct: 3.7,
    cpu_load_avg: '1.22, 1.29, 1.33',
  };

  const stats = ref(loadCached('ns_cache_stats', defaultStats));
  const flows = ref(loadCached('ns_cache_flows', []));
  const devices = ref(loadCached('ns_cache_devices', []));
  const isConnected = ref(false);
  const selectedDevice = ref(null);

  let ws = null;
  let reconnectTimer = null;

  async function fetchInitialData() {
    if (!authStore.token && !localStorage.getItem('nethsecurity_token')) return;
    try {
      const headers = authStore.getAuthHeaders();
      const [resStats, resFlows, resDevices] = await Promise.allSettled([
        fetch('/api/stats', { headers }).then((r) => r.ok ? r.json() : null),
        fetch('/api/flows', { headers }).then((r) => r.ok ? r.json() : null),
        fetch('/api/devices', { headers }).then((r) => r.ok ? r.json() : null),
      ]);

      if (resStats.status === 'fulfilled' && resStats.value) {
        stats.value = resStats.value;
        try { localStorage.setItem('ns_cache_stats', JSON.stringify(resStats.value)); } catch {}
      }
      if (resFlows.status === 'fulfilled' && resFlows.value) {
        flows.value = resFlows.value;
        try { localStorage.setItem('ns_cache_flows', JSON.stringify(resFlows.value)); } catch {}
      }
      if (resDevices.status === 'fulfilled' && resDevices.value) {
        devices.value = resDevices.value;
        try { localStorage.setItem('ns_cache_devices', JSON.stringify(resDevices.value)); } catch {}
        if (selectedDevice.value) {
          const updated = resDevices.value.find((d) => d.mac === selectedDevice.value.mac);
          if (updated) selectedDevice.value = updated;
        }
      }
    } catch (err) {
      console.warn('Erro ao carregar dados iniciais por REST:', err);
    }
  }

  function disconnect() {
    if (reconnectTimer) {
      clearTimeout(reconnectTimer);
      reconnectTimer = null;
    }
    if (ws) {
      ws.onclose = null;
      ws.close();
      ws = null;
    }
    isConnected.value = false;
  }

  function connect() {
    if (!authStore.isAuthenticated && !authStore.token) {
      disconnect();
      return;
    }

    // Dispara carregamento imediato via REST sem esperar o handshake do WebSocket
    fetchInitialData();

    disconnect();

    const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
    const tok = authStore.token ? `?token=${encodeURIComponent(authStore.token)}` : '';
    const wsUrl = `${protocol}//${window.location.host}/ws${tok}`;

    ws = new WebSocket(wsUrl);

    ws.onopen = () => {
      isConnected.value = true;
    };

    let lastCacheWrite = 0;
    ws.onmessage = (event) => {
      try {
        const data = JSON.parse(event.data);
        if (data.type === 'telemetry') {
          const now = Date.now();
          const shouldPersist = now - lastCacheWrite >= 10000;
          if (data.stats) {
            stats.value = data.stats;
            if (shouldPersist) {
              try { localStorage.setItem('ns_cache_stats', JSON.stringify(data.stats)); } catch {}
            }
          }
          if (data.flows) {
            flows.value = data.flows;
          }
          if (data.devices) {
            devices.value = data.devices;
            if (shouldPersist) {
              try { localStorage.setItem('ns_cache_devices', JSON.stringify(data.devices)); } catch {}
            }
            if (selectedDevice.value) {
              const updated = data.devices.find((d) => d.mac === selectedDevice.value.mac);
              if (updated) selectedDevice.value = updated;
            }
          }
          if (shouldPersist) lastCacheWrite = now;
        }
      } catch (err) {
        console.error('Erro processando WebSocket:', err);
      }
    };

    ws.onclose = async (event) => {
      isConnected.value = false;
      if (event.code === 1008 || event.code === 4401) {
        authStore.logout();
        return;
      }
      if (event.code === 1006 && typeof authStore.checkAuth === 'function') {
        const valid = await authStore.checkAuth().catch(() => false);
        if (!valid) {
          authStore.logout();
          return;
        }
      }
      if (authStore.isAuthenticated) {
        reconnectTimer = setTimeout(connect, 2000);
      }
    };

    ws.onerror = () => {
      isConnected.value = false;
    };
  }

  async function dropFlow(flowId) {
    try {
      const res = await fetch(`/api/flows/${encodeURIComponent(flowId)}/drop`, {
        method: 'POST',
        headers: authStore.getAuthHeaders(),
      });
      if (res.status === 401) {
        authStore.logout();
        return { success: false, message: 'Sessão expirada. Faça login novamente.' };
      }
      return await res.json();
    } catch (e) {
      console.error(e);
    }
  }

  async function toggleBlock(ip, block) {
    try {
      const res = await fetch(`/api/devices/${encodeURIComponent(ip)}/toggle-block`, {
        method: 'POST',
        headers: authStore.getAuthHeaders({ 'Content-Type': 'application/json' }),
        body: JSON.stringify({ block }),
      });
      if (res.status === 401) {
        authStore.logout();
        return { success: false, message: 'Sessão expirada. Faça login novamente.' };
      }
      return await res.json();
    } catch (e) {
      console.error(e);
    }
  }

  return {
    stats,
    flows,
    devices,
    isConnected,
    selectedDevice,
    connect,
    disconnect,
    fetchInitialData,
    dropFlow,
    toggleBlock,
  };
});
