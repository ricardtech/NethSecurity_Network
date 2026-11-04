#!/bin/sh
set -e

FIREWALL_TARGET="${1:-firewall}"
BINARY="target/x86_64-unknown-linux-musl/release/nethsecurity_network"

if [ ! -f "$BINARY" ]; then
    echo "❌ Binário estático $BINARY não encontrado!"
    echo "Execute: cargo build --release --target x86_64-unknown-linux-musl"
    exit 1
fi

echo "⏹️ 0. Parando o serviço em execução no firewall..."
ssh "$FIREWALL_TARGET" "/etc/init.d/nethsecurity_network stop 2>/dev/null || true"

echo "🚀 1. Enviando binário autocontido para o firewall ($FIREWALL_TARGET)..."
scp "$BINARY" "$FIREWALL_TARGET:/tmp/nethsecurity_network"
ssh "$FIREWALL_TARGET" "mv -f /tmp/nethsecurity_network /usr/bin/nethsecurity_network && chmod +x /usr/bin/nethsecurity_network"

echo "⚙️ 2. Criando serviço procd /etc/init.d/nethsecurity_network..."
ssh "$FIREWALL_TARGET" 'cat << "EOF" > /etc/init.d/nethsecurity_network
#!/bin/sh /etc/rc.common

USE_PROCD=1
START=95
STOP=10

PROG=/usr/bin/nethsecurity_network

start_service() {
    procd_open_instance
    procd_set_param command "$PROG"
    procd_set_param env PORT=8443 HOST=0.0.0.0 COLLECTOR_MODE=local
    procd_set_param respawn 3600 5 0
    procd_set_param stdout 1
    procd_set_param stderr 1
    procd_close_instance
}
EOF
chmod +x /etc/init.d/nethsecurity_network
'

echo "🔐 3. Garantindo arquivo de credenciais /etc/nethsecurity_network.conf..."
ssh "$FIREWALL_TARGET" '
if [ ! -f /etc/nethsecurity_network.conf ]; then
    echo "# Configuração de Autenticação do NethSecurity Network" > /etc/nethsecurity_network.conf
    echo "AUTH_USER=admin" >> /etc/nethsecurity_network.conf
    echo "AUTH_PASSWORD=admin" >> /etc/nethsecurity_network.conf
    chmod 600 /etc/nethsecurity_network.conf
    echo "Criado /etc/nethsecurity_network.conf com credenciais padrão (admin/admin)"
fi
'

echo "🔄 4. Habilitando no boot e iniciando o serviço..."
ssh "$FIREWALL_TARGET" "/etc/init.d/nethsecurity_network enable && /etc/init.d/nethsecurity_network restart"

echo "✅ 4. Verificando se o serviço está escutando na porta 8443 no firewall..."
ssh "$FIREWALL_TARGET" "netstat -tlpn 2>/dev/null | grep 8443 || ss -tlpn | grep 8443"

echo ""
echo "🎉 DEPLOY CONCLUÍDO COM SUCESSO!"
echo "O NethSecurity Network agora está rodando NATIVO dentro do firewall em modo LOCAL (Zero SSH)!"
echo "Acesse pelo Cloudflare Tunnel: https://fw.ricardtech.top"
echo "Ou pela rede local LAN: http://192.168.16.1:8443"
