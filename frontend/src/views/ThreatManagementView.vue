<script setup>
import { ref, computed, onMounted } from 'vue';
import { 
  ShieldAlert, 
  ShieldCheck, 
  Globe, 
  Layers, 
  Search, 
  AlertTriangle, 
  Check, 
  Ban, 
  RefreshCw,
  Zap
} from '@lucide/vue';

const activeTab = ref('geoip'); // 'geoip' | 'apps'
const searchQuery = ref('');
const loadingCountries = ref(false);
const loadingApps = ref(false);

import { useAuth } from '../composables/useAuth';

const { getAuthHeaders } = useAuth();
const countries = ref([]);
const apps = ref([]);
const toastMsg = ref('');

async function fetchCountries() {
  loadingCountries.value = true;
  try {
    const res = await fetch('/api/security/countries', {
      headers: getAuthHeaders(),
    });
    if (res.ok) {
      countries.value = await res.json();
    }
  } catch (err) {
    console.error('Erro ao buscar países:', err);
  } finally {
    loadingCountries.value = false;
  }
}

async function fetchApps() {
  loadingApps.value = true;
  try {
    const res = await fetch('/api/security/apps', {
      headers: getAuthHeaders(),
    });
    if (res.ok) {
      apps.value = await res.json();
    }
  } catch (err) {
    console.error('Erro ao buscar apps DPI:', err);
  } finally {
    loadingApps.value = false;
  }
}

onMounted(() => {
  fetchCountries();
  fetchApps();
});

async function toggleCountry(country) {
  try {
    const res = await fetch('/api/security/countries/toggle', {
      method: 'POST',
      headers: getAuthHeaders({ 'Content-Type': 'application/json' }),
      body: JSON.stringify({ country_code: country.code }),
    });
    const data = await res.json();
    if (res.ok) {
      country.blocked = !country.blocked;
      toastMsg.value = data.message;
      setTimeout(() => toastMsg.value = '', 3000);
    }
  } catch (err) {
    console.error('Erro ao alterar país:', err);
  }
}

async function toggleApp(app) {
  try {
    const res = await fetch('/api/security/apps/toggle', {
      method: 'POST',
      headers: getAuthHeaders({ 'Content-Type': 'application/json' }),
      body: JSON.stringify({ app_id: app.id }),
    });
    const data = await res.json();
    if (res.ok) {
      app.blocked = !app.blocked;
      toastMsg.value = data.message;
      setTimeout(() => toastMsg.value = '', 3000);
    }
  } catch (err) {
    console.error('Erro ao alterar app DPI:', err);
  }
}

const filteredCountries = computed(() => {
  if (!searchQuery.value) return countries.value;
  const q = searchQuery.value.toLowerCase();
  return countries.value.filter(c => 
    c.name.toLowerCase().includes(q) || 
    c.code.toLowerCase().includes(q)
  );
});

const blockedCount = computed(() => {
  return countries.value.filter(c => c.blocked).length;
});

const blockedAppsCount = computed(() => {
  return apps.value.filter(a => a.blocked).length;
});

// Agrupamento de apps por categoria
const categorizedApps = computed(() => {
  const groups = {};
  apps.value.forEach(app => {
    if (!groups[app.category]) groups[app.category] = [];
    groups[app.category].push(app);
  });
  return groups;
});
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 20px;">
    <!-- Top Header: UniFi Threat Management -->
    <div style="display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 16px;">
      <div>
        <div style="display: flex; align-items: center; gap: 10px;">
          <h1 style="font-size: 20px; font-weight: 800; color: #f8fafc; margin: 0;">Threat Management (Segurança Ativa)</h1>
          <span style="display: inline-flex; align-items: center; gap: 5px; background: rgba(16, 185, 129, 0.15); color: #34d399; border: 1px solid rgba(16, 185, 129, 0.3); font-size: 11px; font-weight: 700; padding: 2px 8px; border-radius: 12px;">
            <span style="width: 6px; height: 6px; border-radius: 50%; background: #34d399; box-shadow: 0 0 6px #34d399;"></span>
            ThreatShield & Netify Ativos
          </span>
        </div>
        <p style="font-size: 12px; color: #8e9cae; margin-top: 4px;">
          Bloqueio geográfico de invasores e filtragem de aplicações direto no kernel do firewall
        </p>
      </div>

      <!-- Abas de Navegação -->
      <div style="display: flex; background: #17202e; border: 1px solid #1f2838; border-radius: 8px; padding: 4px; gap: 4px;">
        <button 
          style="display: flex; align-items: center; gap: 8px; border: none; padding: 8px 16px; border-radius: 6px; font-size: 13px; font-weight: 600; cursor: pointer; transition: all 0.2s;"
          :style="{
            background: activeTab === 'geoip' ? '#0070f3' : 'transparent',
            color: activeTab === 'geoip' ? '#fff' : '#8e9cae'
          }"
          @click="activeTab = 'geoip'"
        >
          <Globe :size="16" />
          <span>GeoIP (Bloqueio por Países)</span>
          <span v-if="blockedCount > 0" style="background: rgba(239, 68, 68, 0.3); color: #ef4444; font-size: 10px; padding: 1px 6px; border-radius: 10px; font-weight: 700;">
            {{ blockedCount }}
          </span>
        </button>

        <button 
          style="display: flex; align-items: center; gap: 8px; border: none; padding: 8px 16px; border-radius: 6px; font-size: 13px; font-weight: 600; cursor: pointer; transition: all 0.2s;"
          :style="{
            background: activeTab === 'apps' ? '#0070f3' : 'transparent',
            color: activeTab === 'apps' ? '#fff' : '#8e9cae'
          }"
          @click="activeTab = 'apps'"
        >
          <Layers :size="16" />
          <span>Bloqueio de Apps (DPI 1-Clique)</span>
          <span v-if="blockedAppsCount > 0" style="background: rgba(239, 68, 68, 0.3); color: #ef4444; font-size: 10px; padding: 1px 6px; border-radius: 10px; font-weight: 700;">
            {{ blockedAppsCount }}
          </span>
        </button>
      </div>
    </div>

    <!-- Toast Notification -->
    <div 
      v-if="toastMsg"
      style="background: #17202e; border: 1px solid #0070f3; color: #38bdf8; padding: 10px 16px; border-radius: 8px; font-size: 12px; font-weight: 600; display: flex; align-items: center; gap: 8px; box-shadow: 0 4px 12px rgba(0,0,0,0.5);"
    >
      <Check :size="16" color="#34d399" />
      <span>{{ toastMsg }}</span>
    </div>

    <!-- ========================================== -->
    <!-- ABA 1: GEOIP / MAPA MUNDI & PAÍSES        -->
    <!-- ========================================== -->
    <div v-if="activeTab === 'geoip'" style="display: flex; flex-direction: column; gap: 20px;">
      <!-- Cards Resumo de Ameaças -->
      <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 16px;">
        <div class="unifi-card" style="padding: 16px; border-left: 3px solid #ef4444;">
          <div style="display: flex; justify-content: space-between; align-items: center; color: #8e9cae; font-size: 12px;">
            <span>Países Bloqueados no Firewall</span>
            <Ban :size="16" color="#ef4444" />
          </div>
          <div style="font-size: 24px; font-weight: 800; color: #ef4444; font-family: monospace; margin-top: 6px;">
            {{ blockedCount }}
          </div>
          <div style="font-size: 11px; color: #8e9cae; margin-top: 2px;">Bloqueio em nível de kernel (nftables banIP)</div>
        </div>

        <div class="unifi-card" style="padding: 16px; border-left: 3px solid #0070f3;">
          <div style="display: flex; justify-content: space-between; align-items: center; color: #8e9cae; font-size: 12px;">
            <span>Ameaças Neutralizadas Hoje</span>
            <ShieldAlert :size="16" color="#38bdf8" />
          </div>
          <div style="font-size: 24px; font-weight: 800; color: #38bdf8; font-family: monospace; margin-top: 6px;">
            142
          </div>
          <div style="font-size: 11px; color: #8e9cae; margin-top: 2px;">Scans de portas e tentativas de brute-force</div>
        </div>

        <div class="unifi-card" style="padding: 16px; border-left: 3px solid #10b981;">
          <div style="display: flex; justify-content: space-between; align-items: center; color: #8e9cae; font-size: 12px;">
            <span>Tráfego Nacional (Brasil 🇧🇷)</span>
            <ShieldCheck :size="16" color="#34d399" />
          </div>
          <div style="font-size: 24px; font-weight: 800; color: #34d399; font-family: monospace; margin-top: 6px;">
            PERMITIDO
          </div>
          <div style="font-size: 11px; color: #8e9cae; margin-top: 2px;">Tráfego local e provedores domésticos liberados</div>
        </div>
      </div>

      <!-- Mapa Mundi Estilizado UniFi (SVG Vetorial) -->
      <div class="unifi-card" style="padding: 24px;">
        <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 16px;">
          <div>
            <h2 style="font-size: 16px; font-weight: 700; color: #f8fafc; margin: 0;">Mapa Mundi de Bloqueio Geográfico</h2>
            <span style="font-size: 12px; color: #8e9cae;">Países em vermelho possuem bloqueio ativo contra invasões e conexões não autorizadas</span>
          </div>
          <div style="display: flex; gap: 14px; align-items: center; font-size: 11px; color: #8e9cae;">
            <span style="display: flex; align-items: center; gap: 6px;">
              <span style="width: 10px; height: 10px; background: #ef4444; border-radius: 3px; box-shadow: 0 0 8px #ef4444;"></span> Bloqueado (Drop)
            </span>
            <span style="display: flex; align-items: center; gap: 6px;">
              <span style="width: 10px; height: 10px; background: #253346; border-radius: 3px;"></span> Conexões Permitidas
            </span>
          </div>
        </div>

        <!-- Representação Visual do Globo / Projeção em SVG -->
        <div style="background: #0d131d; border: 1px solid #1b2434; border-radius: 12px; padding: 24px; position: relative; overflow: hidden; display: flex; justify-content: center;">
          <svg viewBox="0 0 1000 480" style="width: 100%; max-height: 380px; display: block;">
            <defs>
              <radialGradient id="mapGlow" cx="50%" cy="50%" r="50%">
                <stop offset="0%" stop-color="#0070f3" stop-opacity="0.08" />
                <stop offset="100%" stop-color="#0070f3" stop-opacity="0" />
              </radialGradient>
            </defs>
            <rect width="1000" height="480" fill="url(#mapGlow)" />

            <!-- Grade de Coordenadas (Estilo Cyber / UniFi) -->
            <g stroke="#16202e" stroke-width="0.8" stroke-dasharray="3,3">
              <line x1="0" y1="120" x2="1000" y2="120" />
              <line x1="0" y1="240" x2="1000" y2="240" />
              <line x1="0" y1="360" x2="1000" y2="360" />
              <line x1="250" y1="0" x2="250" y2="480" />
              <line x1="500" y1="0" x2="500" y2="480" />
              <line x1="750" y1="0" x2="750" y2="480" />
            </g>

            <!-- AMÉRICA DO NORTE -->
            <path 
              d="M120,80 L280,70 L310,130 L250,220 L180,240 L160,200 L110,140 Z" 
              fill="#253346" 
              stroke="#32455e" 
              stroke-width="1.5"
            />
            <text x="180" y="140" fill="#8e9cae" font-size="11" font-weight="600">América do Norte</text>

            <!-- AMÉRICA DO SUL (Brasil) -->
            <path 
              d="M260,260 L360,270 L380,360 L310,440 L270,390 L240,320 Z" 
              fill="#253346" 
              stroke="#32455e" 
              stroke-width="1.5"
            />
            <text x="290" y="340" fill="#34d399" font-size="12" font-weight="700">Brasil 🇧🇷</text>

            <!-- EUROPA -->
            <path 
              d="M460,90 L570,80 L590,160 L510,190 L460,150 Z" 
              fill="#253346" 
              stroke="#32455e" 
              stroke-width="1.5"
            />
            <text x="490" y="130" fill="#8e9cae" font-size="11" font-weight="600">Europa</text>

            <!-- RÚSSIA / ÁSIA DO NORTE (Foco de Bloqueio ThreatShield) -->
            <path 
              d="M580,70 L890,60 L920,150 L770,180 L600,160 Z" 
              :fill="countries.find(c => c.code === 'RU')?.blocked ? '#ef4444' : '#253346'" 
              stroke="#ef4444" 
              stroke-width="1.5"
              style="transition: all 0.3s; cursor: pointer;"
              @click="toggleCountry(countries.find(c => c.code === 'RU') || { code: 'RU' })"
            />
            <text x="700" y="110" fill="#fff" font-size="12" font-weight="800">RÚSSIA 🇷🇺 (BLOQUEADO)</text>

            <!-- CHINA / ÁSIA ORIENTAL -->
            <path 
              d="M680,190 L850,180 L880,270 L760,300 L660,250 Z" 
              :fill="countries.find(c => c.code === 'CN')?.blocked ? '#ef4444' : '#253346'" 
              stroke="#ef4444" 
              stroke-width="1.5"
              style="transition: all 0.3s; cursor: pointer;"
              @click="toggleCountry(countries.find(c => c.code === 'CN') || { code: 'CN' })"
            />
            <text x="730" y="240" fill="#fff" font-size="12" font-weight="800">CHINA 🇨🇳 (BLOQUEADO)</text>

            <!-- ÁFRICA -->
            <path 
              d="M460,200 L580,210 L590,320 L530,400 L460,350 L440,240 Z" 
              fill="#ef4444" 
              stroke="#b91c1c" 
              stroke-width="1.5"
            />
            <text x="490" y="290" fill="#fff" font-size="11" font-weight="700">África</text>

            <!-- OCEANIA / AUSTRÁLIA -->
            <path 
              d="M780,330 L900,320 L920,410 L810,420 Z" 
              fill="#253346" 
              stroke="#32455e" 
              stroke-width="1.5"
            />
            <text x="820" y="370" fill="#8e9cae" font-size="11" font-weight="600">Oceania</text>
          </svg>
        </div>
      </div>

      <!-- Tabela e Switches de Países Rápidos (1-Clique) -->
      <div class="unifi-card" style="padding: 20px;">
        <div style="display: flex; justify-content: space-between; align-items: center; gap: 16px; margin-bottom: 18px; flex-wrap: wrap;">
          <div>
            <h3 style="font-size: 15px; font-weight: 700; color: #f8fafc; margin: 0;">Lista de Países & Regras de Entrada (Inbound)</h3>
            <span style="font-size: 12px; color: #8e9cae;">Clique em qualquer país para alternar o bloqueio no banIP instantaneamente</span>
          </div>

          <!-- Campo de Busca -->
          <div style="display: flex; align-items: center; gap: 10px; background: #17202e; border: 1px solid #222e40; padding: 7px 12px; border-radius: 8px; width: 280px;">
            <Search :size="15" color="#8e9cae" />
            <input 
              v-model="searchQuery" 
              type="text" 
              placeholder="Filtrar por nome ou sigla (ex: RU, China)..."
              style="background: transparent; border: none; outline: none; color: #f8fafc; font-size: 12px; width: 100%;"
            />
          </div>
        </div>

        <!-- Grade de Cards de Países -->
        <div style="display: grid; grid-template-columns: repeat(auto-fill, minmax(200px, 1fr)); gap: 12px;">
          <div 
            v-for="country in filteredCountries" 
            :key="country.code"
            :style="{
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              background: country.blocked ? 'rgba(239, 68, 68, 0.08)' : '#17202e',
              border: '1px solid ' + (country.blocked ? 'rgba(239, 68, 68, 0.35)' : '#1f2838'),
              padding: '12px 14px',
              borderRadius: '8px',
              cursor: 'pointer',
              transition: 'all 0.2s'
            }"
            @click="toggleCountry(country)"
          >
            <div style="display: flex; align-items: center; gap: 10px;">
              <span style="font-size: 22px;">{{ country.flag }}</span>
              <div>
                <strong style="color: #f8fafc; font-size: 13px; display: block;">{{ country.name }}</strong>
                <span style="font-size: 10px; color: #8e9cae; font-family: monospace;">{{ country.code }}</span>
              </div>
            </div>

            <!-- Botão / Switch do País -->
            <button 
              :style="{
                background: country.blocked ? '#ef4444' : '#1f2838',
                color: country.blocked ? '#fff' : '#8e9cae',
                border: 'none',
                padding: '5px 10px',
                borderRadius: '6px',
                fontSize: '11px',
                fontWeight: '700',
                cursor: 'pointer',
                transition: 'all 0.2s'
              }"
            >
              {{ country.blocked ? 'BLOQUEADO' : 'LIBERADO' }}
            </button>
          </div>
        </div>
      </div>
    </div>

    <!-- ========================================== -->
    <!-- ABA 2: BLOQUEIO DE APPS (DPI 1-CLIQUE)     -->
    <!-- ========================================== -->
    <div v-else-if="activeTab === 'apps'" style="display: flex; flex-direction: column; gap: 20px;">
      <div class="unifi-card" style="padding: 18px 22px; border-left: 3px solid #f59e0b;">
        <div style="display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 12px;">
          <div>
            <h2 style="font-size: 15px; font-weight: 700; color: #f8fafc; margin: 0;">Controle Parental & Bloqueio de Aplicações (Netify DPI)</h2>
            <span style="font-size: 12px; color: #8e9cae;">
              Interrompa o tráfego de redes sociais, vídeos, torrents ou anonimizadores com 1 clique direto nas tabelas do Netifyd
            </span>
          </div>
          <div style="font-size: 13px; color: #f59e0b; font-weight: 700;">
            {{ blockedAppsCount }} aplicações bloqueadas
          </div>
        </div>
      </div>

      <!-- Categorias de Apps -->
      <div v-for="(categoryApps, catName) in categorizedApps" :key="catName" class="unifi-card" style="padding: 20px;">
        <div style="display: flex; align-items: center; gap: 8px; margin-bottom: 14px;">
          <h3 style="font-size: 15px; font-weight: 700; color: #f8fafc; margin: 0;">{{ catName }}</h3>
          <span style="font-size: 11px; color: #8e9cae; background: #17202e; padding: 2px 8px; border-radius: 10px;">
            {{ categoryApps.length }} apps
          </span>
        </div>

        <div style="display: grid; grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); gap: 12px;">
          <div 
            v-for="app in categoryApps" 
            :key="app.id"
            :style="{
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              background: app.blocked ? 'rgba(239, 68, 68, 0.08)' : '#17202e',
              border: '1px solid ' + (app.blocked ? 'rgba(239, 68, 68, 0.35)' : '#1f2838'),
              padding: '12px 16px',
              borderRadius: '8px',
              cursor: 'pointer',
              transition: 'all 0.2s'
            }"
            @click="toggleApp(app)"
          >
            <div style="display: flex; align-items: center; gap: 10px;">
              <span style="font-size: 20px;">{{ app.icon }}</span>
              <div>
                <strong style="color: #f8fafc; font-size: 13px; display: block;">{{ app.name }}</strong>
                <span style="font-size: 10px; color: #8e9cae; font-family: monospace;">{{ app.id }}</span>
              </div>
            </div>

            <div style="display: flex; align-items: center; gap: 10px;">
              <span 
                :style="{
                  fontSize: '10px',
                  fontWeight: '700',
                  color: app.blocked ? '#ef4444' : '#10b981',
                  background: app.blocked ? 'rgba(239, 68, 68, 0.15)' : 'rgba(16, 185, 129, 0.12)',
                  padding: '2px 7px',
                  borderRadius: '4px'
                }"
              >
                {{ app.blocked ? 'BLOQUEADO' : 'LIBERADO' }}
              </span>

              <!-- Switch Estilo UniFi -->
              <div 
                :style="{
                  width: '42px',
                  height: '22px',
                  borderRadius: '12px',
                  background: app.blocked ? '#ef4444' : '#222e40',
                  position: 'relative',
                  transition: 'all 0.2s',
                  flexShrink: 0
                }"
              >
                <div 
                  :style="{
                    width: '16px',
                    height: '16px',
                    borderRadius: '50%',
                    background: '#fff',
                    position: 'absolute',
                    top: '3px',
                    left: app.blocked ? '22px' : '4px',
                    transition: 'all 0.2s'
                  }"
                ></div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
