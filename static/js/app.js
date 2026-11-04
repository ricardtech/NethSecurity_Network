// NethSecurity Network - Lógica do Frontend (Português do Brasil)

let ws = null;
let currentTab = 'dashboard';
let telemetryData = {
  stats: null,
  flows: [],
  devices: []
};

let flowFilter = 'all';
let flowSearch = '';
let deviceFilter = 'all';
let deviceSearch = '';

// Buffer para o Gráfico de Tráfego WAN
const chartHistory = {
  labels: [],
  rx: new Array(30).fill(0),
  tx: new Array(30).fill(0)
};

// Inicialização
document.addEventListener('DOMContentLoaded', () => {
  setupTabs();
  setupFilters();
  connectWebSocket();
  initTrafficChart();
});

// Navegação entre Abas
function setupTabs() {
  const tabs = document.querySelectorAll('.nav-tab');
  tabs.forEach(tab => {
    tab.addEventListener('click', () => {
      const target = tab.dataset.tab;
      switchTab(target);
    });
  });
}

function switchTab(tabId) {
  currentTab = tabId;
  document.querySelectorAll('.nav-tab').forEach(t => {
    t.classList.toggle('active', t.dataset.tab === tabId);
  });
  document.querySelectorAll('.tab-pane').forEach(p => {
    p.classList.toggle('active', p.id === `tab-${tabId}`);
  });

  if (tabId === 'topology') {
    renderTopology();
  }
}

// Filtros de Live Flows e Dispositivos
function setupFilters() {
  const flowPills = document.querySelectorAll('.flows-toolbar .pill');
  flowPills.forEach(pill => {
    pill.addEventListener('click', () => {
      flowPills.forEach(p => p.classList.remove('active'));
      pill.classList.add('active');
      flowFilter = pill.dataset.filter;
      renderLiveFlows();
    });
  });

  const searchInput = document.getElementById('flows-search');
  if (searchInput) {
    searchInput.addEventListener('input', (e) => {
      flowSearch = e.target.value.toLowerCase();
      renderLiveFlows();
    });
  }

  const devPills = document.querySelectorAll('.devices-toolbar .pill');
  devPills.forEach(pill => {
    pill.addEventListener('click', () => {
      devPills.forEach(p => p.classList.remove('active'));
      pill.classList.add('active');
      deviceFilter = pill.dataset.devfilter;
      renderDevices();
    });
  });

  const devSearchInput = document.getElementById('devices-search');
  if (devSearchInput) {
    devSearchInput.addEventListener('input', (e) => {
      deviceSearch = e.target.value.toLowerCase();
      renderDevices();
    });
  }
}

// Conexão WebSocket em Tempo Real (Instantâneo)
function connectWebSocket() {
  const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
  const wsUrl = `${protocol}//${window.location.host}/ws`;

  const statusEl = document.getElementById('gateway-status');

  ws = new WebSocket(wsUrl);

  ws.onopen = () => {
    if (statusEl) {
      statusEl.textContent = '192.168.16.1 (Online - Tempo Real)';
    }
  };

  ws.onmessage = (event) => {
    try {
      const data = JSON.parse(event.data);
      if (data.type === 'telemetry') {
        telemetryData = data;
        
        // Atualizações automáticas e instantâneas a cada tick do WebSocket
        updateDashboard();
        if (currentTab === 'liveflows') renderLiveFlows();
        if (currentTab === 'devices') renderDevices();
        if (currentTab === 'topology') updateTopologySpeeds();
      }
    } catch (err) {
      console.error('Erro processando telemetria:', err);
    }
  };

  ws.onclose = () => {
    if (statusEl) {
      statusEl.textContent = '192.168.16.1 (Reconectando...)';
    }
    setTimeout(connectWebSocket, 1500);
  };
}

// Atualização da Visão Geral (Dashboard)
function updateDashboard() {
  if (!telemetryData.stats) return;

  const s = telemetryData.stats;

  document.getElementById('wan-download').textContent = formatSpeed(s.wan_download_bps);
  document.getElementById('wan-upload').textContent = formatSpeed(s.wan_upload_bps);
  document.getElementById('total-flows').textContent = s.total_active_flows.toLocaleString('pt-BR');
  document.getElementById('total-devices').textContent = s.total_devices_online.toString();

  document.getElementById('badge-flows-count').textContent = s.total_active_flows;
  document.getElementById('badge-devices-count').textContent = s.total_devices_online;

  const uptimeEl = document.getElementById('system-uptime');
  if (uptimeEl && s.uptime) {
    uptimeEl.textContent = `Uptime: ${s.uptime.split(',')[0].replace('up', '').trim()}`;
  }

  // Atualizar Gráfico de Throughput
  chartHistory.rx.push(s.wan_download_bps / 1000000); // Mbps
  chartHistory.rx.shift();
  chartHistory.tx.push(s.wan_upload_bps / 1000000);
  chartHistory.tx.shift();
  drawTrafficChart();

  renderTopDevices();
  renderDpiGrid();
}

// Renderizar Top Dispositivos na Visão Geral
function renderTopDevices() {
  const container = document.getElementById('top-devices-list');
  if (!container || !telemetryData.devices) return;

  const sorted = [...telemetryData.devices].sort((a, b) => {
    return (b.rx_speed_bps + b.tx_speed_bps) - (a.rx_speed_bps + a.tx_speed_bps);
  }).slice(0, 5);

  if (sorted.length === 0) {
    container.innerHTML = '<div class="empty-state">Nenhum dispositivo ativo no momento</div>';
    return;
  }

  container.innerHTML = sorted.map(dev => `
    <div class="top-item">
      <div class="top-item-info">
        <span class="top-item-icon">${getDeviceIcon(dev.device_type)}</span>
        <div>
          <span class="top-item-name">${escapeHtml(dev.hostname)}</span>
          <span class="top-item-ip">${dev.ip} • ${dev.vendor} • <strong style="color: #38bdf8;">${dev.link}</strong></span>
        </div>
      </div>
      <div class="top-item-speed">
        <div>↓ ${formatSpeed(dev.rx_speed_bps)}</div>
        <div style="color: #34d399; font-size: 11px;">↑ ${formatSpeed(dev.tx_speed_bps)}</div>
      </div>
    </div>
  `).join('');
}

// Renderizar Grid de Aplicações DPI
function renderDpiGrid() {
  const container = document.getElementById('dpi-applications-grid');
  if (!container || !telemetryData.flows) return;

  const appMap = {};
  telemetryData.flows.forEach(f => {
    const app = f.app_name || 'Outros';
    appMap[app] = (appMap[app] || 0) + 1;
  });

  const topApps = Object.entries(appMap)
    .sort((a, b) => b[1] - a[1])
    .slice(0, 6);

  container.innerHTML = topApps.map(([name, count]) => `
    <div class="dpi-item">
      <div class="dpi-icon">${getAppIcon(name)}</div>
      <div>
        <span class="dpi-name">${escapeHtml(name)}</span>
        <span class="dpi-flows">${count} conexões ativas</span>
      </div>
    </div>
  `).join('');
}

// Renderizar Tabela de Live Flows
function renderLiveFlows() {
  const tbody = document.getElementById('flows-tbody');
  const countEl = document.getElementById('flows-filtered-count');
  if (!tbody || !telemetryData.flows) return;

  let flows = telemetryData.flows.filter(f => {
    if (flowFilter === 'established' && !f.state.includes('ESTABLISHED')) return false;
    if (flowFilter === 'blocked' && f.status !== 'bloqueado') return false;
    if (flowFilter === 'highspeed' && (f.rx_speed_bps + f.tx_speed_bps) < 400000) return false;

    if (flowSearch) {
      const match = f.src_ip.includes(flowSearch) ||
                    f.dst_ip.includes(flowSearch) ||
                    f.src_name.toLowerCase().includes(flowSearch) ||
                    f.dst_name.toLowerCase().includes(flowSearch) ||
                    f.app_name.toLowerCase().includes(flowSearch) ||
                    f.protocol.toLowerCase().includes(flowSearch);
      if (!match) return false;
    }
    return true;
  });

  if (countEl) countEl.textContent = flows.length;

  if (flows.length === 0) {
    tbody.innerHTML = `<tr><td colspan="9" class="empty-state">Nenhum fluxo encontrado para os filtros atuais.</td></tr>`;
    return;
  }

  tbody.innerHTML = flows.slice(0, 100).map(f => `
    <tr>
      <td class="mono" style="font-size: 11px;">${f.timestamp}</td>
      <td>
        <div class="host-cell">
          <span class="host-name">${escapeHtml(f.src_name)}</span>
          <span class="host-ip">${f.src_ip}:${f.src_port}</span>
        </div>
      </td>
      <td style="color: var(--color-accent); font-weight: bold;">→</td>
      <td>
        <div class="host-cell">
          <span class="host-name">${escapeHtml(f.dst_name)}</span>
          <span class="host-ip">${f.dst_ip}:${f.dst_port}</span>
        </div>
      </td>
      <td>
        <span class="badge-app">
          ${getAppIcon(f.app_name)} ${escapeHtml(f.app_name)}
        </span>
      </td>
      <td class="mono">
        <strong>${f.protocol}</strong>
        <span style="font-size: 10px; color: var(--text-muted); display: block;">${f.state}</span>
      </td>
      <td class="mono">
        <div style="color: #38bdf8;">↓ ${formatSpeed(f.rx_speed_bps)}</div>
        <div style="color: #34d399; font-size: 11px;">↑ ${formatSpeed(f.tx_speed_bps)}</div>
      </td>
      <td>
        <span class="badge-status ${f.status}">
          ${f.status === 'bloqueado' ? 'BLOQUEADO' : 'PERMITIDO'}
        </span>
      </td>
      <td style="text-align: right;">
        <button class="btn-drop" title="Encerrar conexão no conntrack" onclick="dropConnection('${escapeHtml(f.id)}')">
          Encerrar
        </button>
      </td>
    </tr>
  `).join('');
}

// Renderizar Tabela de Dispositivos (Estilo UniFi Network com Link e Tráfego Mensal)
function renderDevices() {
  const tbody = document.getElementById('devices-tbody');
  if (!tbody || !telemetryData.devices) return;

  let devices = telemetryData.devices.filter(d => {
    if (deviceFilter !== 'all' && d.device_type !== deviceFilter) return false;
    if (deviceSearch) {
      const match = d.hostname.toLowerCase().includes(deviceSearch) ||
                    d.ip.includes(deviceSearch) ||
                    d.mac.toLowerCase().includes(deviceSearch) ||
                    d.vendor.toLowerCase().includes(deviceSearch) ||
                    d.link.toLowerCase().includes(deviceSearch);
      if (!match) return false;
    }
    return true;
  });

  if (devices.length === 0) {
    tbody.innerHTML = `<tr><td colspan="9" class="empty-state">Nenhum dispositivo encontrado.</td></tr>`;
    return;
  }

  // Calcular maior consumo do mês para calcular a proporção da barra
  const maxMonthly = Math.max(...devices.map(d => d.monthly_bytes), 1);

  tbody.innerHTML = devices.map(d => {
    const isGbe = d.link.includes('GbE') || d.link.includes('Cabo');
    const linkBadgeClass = isGbe ? 'gbe' : 'wifi';
    const linkIcon = isGbe ? '🔌' : '📶';
    const percentFill = Math.min(Math.round((d.monthly_bytes / maxMonthly) * 100), 100);

    return `
      <tr>
        <td>
          <div style="display: flex; align-items: center; gap: 12px;">
            <span style="font-size: 22px;">${getDeviceIcon(d.device_type)}</span>
            <div>
              <strong style="color: var(--text-primary); font-size: 13px; display: block;">${escapeHtml(d.hostname)}</strong>
              <span style="font-size: 11px; color: var(--text-muted);">${d.device_type.toUpperCase()}</span>
            </div>
          </div>
        </td>
        <td class="mono" style="font-weight: 600;">
          ${d.ip}
          <span class="badge-iptype ${d.ip_type === 'Estático' ? 'static' : 'dhcp'}">${d.ip_type}</span>
        </td>
        <td class="mono" style="font-size: 11px; color: var(--text-muted);">${d.mac.toUpperCase()}</td>
        <td>
          <span class="badge-vendor">${escapeHtml(d.vendor)}</span>
        </td>
        <td>
          <span class="badge-link ${linkBadgeClass}">
            ${linkIcon} ${escapeHtml(d.link)}
          </span>
        </td>
        <td class="mono">
          <div style="color: #38bdf8;">↓ ${formatSpeed(d.rx_speed_bps)}</div>
          <div style="color: #34d399; font-size: 11px;">↑ ${formatSpeed(d.tx_speed_bps)}</div>
        </td>
        <td>
          <div class="monthly-bar-wrapper">
            <span class="monthly-bar-text">${formatBytes(d.monthly_bytes)}</span>
            <div class="monthly-bar-bg">
              <div class="monthly-bar-fill" style="width: ${percentFill}%;"></div>
            </div>
          </div>
        </td>
        <td>
          <span class="status-pill active">Online</span>
        </td>
        <td style="text-align: right;">
          <button class="btn-block" onclick="toggleBlockDevice('${d.ip}', true)">
            Pausar Acesso
          </button>
        </td>
      </tr>
    `;
  }).join('');
}

// Renderizar Topologia Visual Estilo UniFi Network
let lastTopologyDeviceCount = 0;

function renderTopology() {
  const svg = document.getElementById('topology-svg');
  if (!svg || !telemetryData.devices) return;

  const width = svg.clientWidth || 1000;
  const height = 640;
  svg.setAttribute('viewBox', `0 0 ${width} ${height}`);

  const centerX = width / 2;
  const centerY = height / 2;

  const devices = telemetryData.devices;
  const count = devices.length;
  if (count === 0) return;

  const radius = Math.min(width, height) * 0.40;

  let elements = `
    <defs>
      <radialGradient id="gatewayGlow" cx="50%" cy="50%" r="50%">
        <stop offset="0%" stop-color="#0284c7" stop-opacity="0.35"/>
        <stop offset="100%" stop-color="#0284c7" stop-opacity="0"/>
      </radialGradient>
      <filter id="glowEffect" x="-20%" y="-20%" width="140%" height="140%">
        <feGaussianBlur stdDeviation="3" result="blur"/>
        <feComposite in="SourceGraphic" in2="blur" operator="over"/>
      </filter>
    </defs>
  `;

  // Desenhar Linhas dos Dispositivos até o Gateway
  devices.forEach((dev, i) => {
    const angle = (i / count) * 2 * Math.PI;
    const devX = centerX + Math.cos(angle) * radius;
    const devY = centerY + Math.sin(angle) * radius;

    const isActive = (dev.rx_speed_bps + dev.tx_speed_bps) > 10000;
    const isGbe = dev.link.includes('GbE') || dev.link.includes('Cabo');
    const strokeColor = isGbe ? (isActive ? '#34d399' : '#1e3a2b') : (isActive ? '#38bdf8' : '#1e293b');
    const strokeWidth = isActive ? '2.5' : '1.2';

    elements += `
      <line id="link-line-${dev.mac.replace(/:/g, '')}" x1="${centerX}" y1="${centerY}" x2="${devX}" y2="${devY}" stroke="${strokeColor}" stroke-width="${strokeWidth}" stroke-dasharray="${isActive ? '4,4' : 'none'}"/>
    `;

    // Nó do Dispositivo (com nome completo e link)
    elements += `
      <g transform="translate(${devX}, ${devY})" class="topology-node" style="cursor: pointer;">
        <circle r="24" fill="#18202c" stroke="${isActive ? '#38bdf8' : '#30363d'}" stroke-width="2"/>
        <text text-anchor="middle" dy="7" font-size="15">${getDeviceIcon(dev.device_type)}</text>
        <text text-anchor="middle" dy="40" fill="#f8fafc" font-size="12" font-weight="600">${escapeHtml(dev.hostname)}</text>
        <text text-anchor="middle" dy="54" fill="#94a3b8" font-size="10" font-family="monospace">${dev.ip} • ${dev.link.split(' ')[0]}</text>
        <text id="node-speed-${dev.mac.replace(/:/g, '')}" text-anchor="middle" dy="67" fill="${isActive ? '#38bdf8' : '#64748b'}" font-size="10" font-weight="600" font-family="monospace">
          ${formatSpeed(dev.rx_speed_bps)}
        </text>
      </g>
    `;
  });

  // Nó Central: Gateway NethSecurity
  elements += `
    <circle cx="${centerX}" cy="${centerY}" r="75" fill="url(#gatewayGlow)"/>
    <circle cx="${centerX}" cy="${centerY}" r="44" fill="#121820" stroke="#0284c7" stroke-width="3" filter="url(#glowEffect)"/>
    <text x="${centerX}" y="${centerY - 4}" text-anchor="middle" font-size="24">🛡️</text>
    <text x="${centerX}" y="${centerY + 18}" text-anchor="middle" fill="#f8fafc" font-size="12" font-weight="700">NethSecurity Gateway</text>
    <text x="${centerX}" y="${centerY + 64}" text-anchor="middle" fill="#38bdf8" font-size="12" font-weight="600" font-family="monospace">192.168.16.1</text>
  `;

  svg.innerHTML = elements;
  lastTopologyDeviceCount = count;
}

// Atualizar velocidades na Topologia de forma instantânea sem resetar o SVG
function updateTopologySpeeds() {
  if (!telemetryData.devices) return;
  if (telemetryData.devices.length !== lastTopologyDeviceCount) {
    renderTopology();
    return;
  }

  telemetryData.devices.forEach(dev => {
    const key = dev.mac.replace(/:/g, '');
    const speedEl = document.getElementById(`node-speed-${key}`);
    const lineEl = document.getElementById(`link-line-${key}`);
    const isActive = (dev.rx_speed_bps + dev.tx_speed_bps) > 10000;
    const isGbe = dev.link.includes('GbE') || dev.link.includes('Cabo');

    if (speedEl) {
      speedEl.textContent = formatSpeed(dev.rx_speed_bps);
      speedEl.setAttribute('fill', isActive ? '#38bdf8' : '#64748b');
    }

    if (lineEl) {
      const strokeColor = isGbe ? (isActive ? '#34d399' : '#1e3a2b') : (isActive ? '#38bdf8' : '#1e293b');
      lineEl.setAttribute('stroke', strokeColor);
      lineEl.setAttribute('stroke-width', isActive ? '2.5' : '1.2');
      lineEl.setAttribute('stroke-dasharray', isActive ? '4,4' : 'none');
    }
  });
}

// Gráfico de Tráfego WAN
let chartCtx = null;
function initTrafficChart() {
  const canvas = document.getElementById('traffic-canvas');
  if (canvas) {
    chartCtx = canvas.getContext('2d');
    drawTrafficChart();
  }
}

function drawTrafficChart() {
  if (!chartCtx) return;

  const canvas = chartCtx.canvas;
  const w = canvas.width;
  const h = canvas.height;

  chartCtx.clearRect(0, 0, w, h);

  // Grade
  chartCtx.strokeStyle = '#1e293b';
  chartCtx.lineWidth = 1;
  for (let y = 40; y < h; y += 50) {
    chartCtx.beginPath();
    chartCtx.moveTo(0, y);
    chartCtx.lineTo(w, y);
    chartCtx.stroke();
  }

  drawLine(chartHistory.rx, '#38bdf8', 'rgba(56, 189, 248, 0.1)');
  drawLine(chartHistory.tx, '#34d399', 'rgba(52, 211, 153, 0.08)');
}

function drawLine(data, strokeColor, fillColor) {
  const canvas = chartCtx.canvas;
  const w = canvas.width;
  const h = canvas.height - 20;

  const maxVal = Math.max(...data, 1.0);
  const stepX = w / (data.length - 1);

  chartCtx.beginPath();
  data.forEach((val, i) => {
    const x = i * stepX;
    const y = h - (val / maxVal) * (h - 30);
    if (i === 0) chartCtx.moveTo(x, y);
    else chartCtx.lineTo(x, y);
  });

  chartCtx.strokeStyle = strokeColor;
  chartCtx.lineWidth = 2.5;
  chartCtx.stroke();

  chartCtx.lineTo(w, h);
  chartCtx.lineTo(0, h);
  chartCtx.closePath();
  chartCtx.fillStyle = fillColor;
  chartCtx.fill();
}

// Ações no Firewall
async function dropConnection(flowId) {
  try {
    const res = await fetch(`/api/flows/${encodeURIComponent(flowId)}/drop`, { method: 'POST' });
    const data = await res.json();
    showToast(data.message || 'Conexão encerrada!');
  } catch (err) {
    showToast('Erro ao encerrar conexão: ' + err);
  }
}

async function toggleBlockDevice(ip, block) {
  try {
    const res = await fetch(`/api/devices/${encodeURIComponent(ip)}/toggle-block`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ block })
    });
    const data = await res.json();
    showToast(data.message || 'Comando aplicado no firewall!');
  } catch (err) {
    showToast('Erro ao aplicar comando: ' + err);
  }
}

// Funções Auxiliares de Formatação
function formatSpeed(bps) {
  if (!bps || bps === 0) return '0 bps';
  if (bps < 1000) return `${bps} bps`;
  if (bps < 1000000) return `${(bps / 1000).toFixed(1)} KB/s`;
  return `${(bps / 1000000).toFixed(2)} MB/s`;
}

function formatBytes(bytes) {
  if (!bytes || bytes === 0) return '0 B';
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1048576) return `${(bytes / 1024).toFixed(1)} KB`;
  if (bytes < 1073741824) return `${(bytes / 1048576).toFixed(1)} MB`;
  return `${(bytes / 1073741824).toFixed(2)} GB`;
}

function getDeviceIcon(type) {
  switch (type) {
    case 'smartphone': return '📱';
    case 'tablet': return '📱';
    case 'desktop': return '🖥️';
    case 'laptop': return '💻';
    case 'tv': return '📺';
    case 'smartplug': return '🔌';
    case 'printer': return '🖨️';
    case 'iot': return '🔊';
    case 'router': return '📡';
    default: return '💻';
  }
}

function getAppIcon(name) {
  const n = (name || '').toLowerCase();
  if (n.indexOf('whatsapp') !== -1) return '💬';
  if (n.indexOf('youtube') !== -1 || n.indexOf('google') !== -1) return '▶️';
  if (n.indexOf('dns') !== -1) return '🛡️';
  if (n.indexOf('iot') !== -1 || n.indexOf('tuya') !== -1) return '💡';
  if (n.indexOf('ssh') !== -1) return '⌨️';
  if (n.indexOf('voz') !== -1 || n.indexOf('streaming') !== -1) return '🎧';
  return '🌐';
}

function escapeHtml(str) {
  if (!str) return '';
  return str.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
}

function showToast(msg) {
  const toast = document.getElementById('toast');
  if (toast) {
    toast.textContent = msg;
    toast.classList.add('show');
    setTimeout(() => toast.classList.remove('show'), 3500);
  }
}
