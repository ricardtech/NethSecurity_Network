<script setup>
import { Shield, ShieldAlert, ShieldCheck } from '@lucide/vue';
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 24px;">
    <!-- Visão Geral de Zonas UniFi / NethSecurity fw4 -->
    <div class="unifi-card">
      <div style="margin-bottom: 20px;">
        <h2 style="font-size: 16px; font-weight: 700;">Zone-Based Firewall (NethSecurity fw4 / nftables)</h2>
        <p style="font-size: 12px; color: #8e9cae;">Segurança de tráfego por zona de rede (LAN, WAN, WireGuard)</p>
      </div>

      <div class="kpi-grid" style="grid-template-columns: repeat(auto-fit, minmax(320px, 1fr)); margin-bottom: 0;">
        <div class="unifi-card" style="background: #17202e; border: 1px solid #222e40;">
          <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 12px;">
            <strong style="color: #38bdf8; font-size: 14px;">ZONA LAN (REDE LOCAL)</strong>
            <span style="background: rgba(16, 185, 129, 0.12); color: #10b981; padding: 2px 8px; border-radius: 12px; font-size: 11px; font-weight: 700;">Ativa</span>
          </div>
          <div style="font-size: 12px; color: #8e9cae; display: flex; flex-direction: column; gap: 6px;">
            <div><strong>Redes vinculadas:</strong> lan, wg0, wg2</div>
            <div><strong>Entrada (Input):</strong> <span style="color: #10b981; font-weight: 600;">ACCEPT</span></div>
            <div><strong>Saída (Output):</strong> <span style="color: #10b981; font-weight: 600;">ACCEPT</span></div>
            <div><strong>Encaminhamento (Forward):</strong> <span style="color: #10b981; font-weight: 600;">ACCEPT</span></div>
          </div>
        </div>

        <div class="unifi-card" style="background: #17202e; border: 1px solid #222e40;">
          <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 12px;">
            <strong style="color: #fb923c; font-size: 14px;">ZONA WAN (INTERNET)</strong>
            <span style="background: rgba(16, 185, 129, 0.12); color: #10b981; padding: 2px 8px; border-radius: 12px; font-size: 11px; font-weight: 700;">Protegida</span>
          </div>
          <div style="font-size: 12px; color: #8e9cae; display: flex; flex-direction: column; gap: 6px;">
            <div><strong>Interfaces:</strong> eth0, pppoe-wan, wan_6</div>
            <div><strong>Entrada (Input):</strong> <span style="color: #ef4444; font-weight: 600;">REJECT (Bloqueio Automático)</span></div>
            <div><strong>Saída (Output):</strong> <span style="color: #10b981; font-weight: 600;">ACCEPT</span></div>
            <div><strong>Encaminhamento (Forward):</strong> <span style="color: #ef4444; font-weight: 600;">REJECT</span></div>
          </div>
        </div>
      </div>
    </div>

    <!-- Tabela de Regras Ativas -->
    <div class="unifi-card">
      <h3 style="font-size: 15px; font-weight: 700; margin-bottom: 16px;">Regras do Firewall Ativas no Kernel Linux</h3>
      <div class="unifi-table-box">
        <table class="unifi-table">
          <thead>
            <tr>
              <th>Nome da Regra</th>
              <th>Zona de Origem</th>
              <th>Zona de Destino</th>
              <th>Protocolo</th>
              <th>Ação (Target)</th>
              <th>Log</th>
              <th>Status</th>
            </tr>
          </thead>
          <tbody>
            <tr>
              <td><strong style="color: #f8fafc;">Allow-ICMPv6-Forward</strong></td>
              <td>ZONA WAN</td>
              <td>Todas as Redes (*)</td>
              <td style="font-family: monospace;">ICMPv6 (echo-request, unreachable)</td>
              <td><span style="background: rgba(16, 185, 129, 0.12); color: #10b981; padding: 2px 6px; border-radius: 4px; font-weight: 700;">ACCEPT</span></td>
              <td>Não</td>
              <td><span style="color: #10b981; font-weight: 600;">Ativa</span></td>
            </tr>
            <tr>
              <td><strong style="color: #f8fafc;">Allow-DHCP-Renew</strong></td>
              <td>ZONA WAN</td>
              <td>Firewall Local</td>
              <td style="font-family: monospace;">UDP (Portas 67/68)</td>
              <td><span style="background: rgba(16, 185, 129, 0.12); color: #10b981; padding: 2px 6px; border-radius: 4px; font-weight: 700;">ACCEPT</span></td>
              <td>Não</td>
              <td><span style="color: #10b981; font-weight: 600;">Ativa</span></td>
            </tr>
            <tr>
              <td><strong style="color: #f8fafc;">Drop-Invalid-Packets</strong></td>
              <td>Todas as Redes (*)</td>
              <td>Todas as Redes (*)</td>
              <td style="font-family: monospace;">TCP/UDP (Estado Inválido)</td>
              <td><span style="background: rgba(239, 68, 68, 0.12); color: #ef4444; padding: 2px 6px; border-radius: 4px; font-weight: 700;">DROP</span></td>
              <td>Sim</td>
              <td><span style="color: #10b981; font-weight: 600;">Ativa</span></td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </div>
</template>
