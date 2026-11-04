export function formatSpeed(bps) {
  if (!bps || bps === 0) return '0 bps';
  if (bps < 1000) return `${bps} bps`;
  if (bps < 1000000) return `${(bps / 1000).toFixed(1)} KB/s`;
  return `${(bps / 1000000).toFixed(2)} MB/s`;
}

export function formatBytes(bytes) {
  if (!bytes || bytes === 0) return '0 B';
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1048576) return `${(bytes / 1024).toFixed(1)} KB`;
  if (bytes < 1073741824) return `${(bytes / 1048576).toFixed(1)} MB`;
  if (bytes < 1099511627776) return `${(bytes / 1073741824).toFixed(2)} GB`;
  return `${(bytes / 1099511627776).toFixed(2)} TB`;
}

export function getDeviceEmoji(type) {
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

export function formatUptimePt(raw) {
  if (!raw || raw === 'Carregando...' || raw === 'Iniciando...') return 'Iniciando...';
  let str = raw.trim();
  
  // Traduz termos preservando toda a informação original
  str = str.replace(/\bup\b/gi, 'ativo há');
  str = str.replace(/\bdays\b/gi, 'dias');
  str = str.replace(/\bday\b/gi, 'dia');
  str = str.replace(/\bhours\b/gi, 'horas');
  str = str.replace(/\bhour\b/gi, 'hora');
  str = str.replace(/\bminutes\b/gi, 'minutos');
  str = str.replace(/\bminute\b/gi, 'minuto');
  str = str.replace(/load average:/gi, 'carga média:');
  
  return str;
}
