'use strict';

/* ============================================================
   helpers
   ============================================================ */
function cssVar(name) {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim();
}

let C = {};

function refreshColors() {
  C = {
    cyan: cssVar('--cyan') || '#89dceb',
    green: cssVar('--green') || '#a6e3a1',
    pink: cssVar('--pink') || '#f5c2e7',
    violet: cssVar('--violet') || '#cba6f7',
    amber: cssVar('--amber') || '#f9e2af',
    red: cssVar('--red') || '#f38ba8',
    muted: cssVar('--muted') || '#a6adc8',
    faint: cssVar('--faint') || '#6c7086',
    bg: cssVar('--bg') || '#11111b',
    grid: cssVar('--grid-line') || 'rgba(205, 214, 244, 0.1)',
    gridStrong: cssVar('--border-strong') || 'rgba(205, 214, 244, 0.2)',
  };
}

const THEME_KEY = 'lantel-theme';
const SIDEBAR_KEY = 'lantel-sidebar-collapsed';
const DEFAULT_THEME = 'mocha';
const THEMES = [
  {
    id: 'mocha',
    name: 'Catppuccin Mocha',
    base: '#1e1e2e',
    swatches: ['#cba6f7', '#89b4fa', '#a6e3a1', '#1e1e2e'],
  },
  {
    id: 'macchiato',
    name: 'Catppuccin Macchiato',
    base: '#24273a',
    swatches: ['#c6a0f6', '#8aadf4', '#a6da95', '#24273a'],
  },
  {
    id: 'frappe',
    name: 'Catppuccin Frappé',
    base: '#303446',
    swatches: ['#ca9ee6', '#8caaee', '#a6d189', '#303446'],
  },
  {
    id: 'latte',
    name: 'Catppuccin Latte',
    base: '#eff1f5',
    swatches: ['#8839ef', '#1e66f5', '#40a02b', '#eff1f5'],
  },
  {
    id: 'dracula',
    name: 'Dracula',
    base: '#282a36',
    swatches: ['#bd93f9', '#8be9fd', '#50fa7b', '#282a36'],
  },
];

const $ = (selector, root = document) => root.querySelector(selector);
const $$ = (selector, root = document) => [...root.querySelectorAll(selector)];

function esc(value) {
  return String(value ?? '').replace(/[&<>"']/g, (char) => ({
    '&': '&amp;',
    '<': '&lt;',
    '>': '&gt;',
    '"': '&quot;',
    "'": '&#39;',
  }[char]));
}

function clamp(value, min, max) {
  return Math.min(max, Math.max(min, value));
}

function debounce(fn, ms) {
  let timer = null;
  return (...args) => {
    clearTimeout(timer);
    timer = setTimeout(() => fn(...args), ms);
  };
}

const pad2 = (value) => String(value).padStart(2, '0');

function fmtMs(ms) {
  if (ms == null || !Number.isFinite(ms)) return '—';
  if (ms < 1) return `${ms.toFixed(2)} ms`;
  if (ms < 10) return `${ms.toFixed(1)} ms`;
  return `${Math.round(ms)} ms`;
}

function fmtBps(bps) {
  if (bps == null || !Number.isFinite(bps) || bps < 0) return '—';
  if (bps < 1024) return `${bps.toFixed(0)} B/s`;
  if (bps < 1024 ** 2) return `${(bps / 1024).toFixed(1)} KiB/s`;
  if (bps < 1024 ** 3) return `${(bps / 1024 ** 2).toFixed(2)} MiB/s`;
  return `${(bps / 1024 ** 3).toFixed(2)} GiB/s`;
}

function fmtBpsShort(bps) {
  const value = Number(bps) || 0;
  if (value >= 1024 ** 3) return `${(value / 1024 ** 3).toFixed(1)}G`;
  if (value >= 1024 ** 2) return `${(value / 1024 ** 2).toFixed(1)}M`;
  if (value >= 1024) return `${(value / 1024).toFixed(0)}K`;
  return `${Math.round(value)}`;
}

function fmtBytes(bytes) {
  if (bytes == null || !Number.isFinite(bytes)) return '—';
  if (bytes < 1024) return `${bytes.toFixed(0)} B`;
  if (bytes < 1024 ** 2) return `${(bytes / 1024).toFixed(1)} KiB`;
  if (bytes < 1024 ** 3) return `${(bytes / 1024 ** 2).toFixed(1)} MiB`;
  return `${(bytes / 1024 ** 3).toFixed(2)} GiB`;
}

function fmtGiB(mib) {
  if (mib == null || !Number.isFinite(mib)) return '—';
  return `${(mib / 1024).toFixed(1)} GiB`;
}

function fmtGiBShort(mib) {
  if (mib == null || !Number.isFinite(mib)) return '—';
  return `${(mib / 1024).toFixed(1)}G`;
}

function pctRatio(ratio, digits = 2) {
  if (ratio == null || !Number.isFinite(ratio)) return '—';
  return `${(ratio * 100).toFixed(digits)}%`;
}

function fmtUptime(seconds) {
  if (seconds == null || !Number.isFinite(seconds)) return '—';
  const days = Math.floor(seconds / 86400);
  const hours = Math.floor((seconds % 86400) / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  if (days > 0) return `${days} 天 ${hours} 小时`;
  if (hours > 0) return `${hours} 小时 ${minutes} 分`;
  return `${minutes} 分钟`;
}

function fmtClock(ts) {
  const date = new Date(ts * 1000);
  return `${pad2(date.getHours())}:${pad2(date.getMinutes())}`;
}

function fmtTime(ts) {
  const date = new Date(ts * 1000);
  return `${pad2(date.getHours())}:${pad2(date.getMinutes())}:${pad2(date.getSeconds())}`;
}

function fmtRelative(ts) {
  if (!ts) return '未知';
  const diff = Math.max(0, Math.floor(Date.now() / 1000 - ts));
  if (diff < 10) return '刚刚';
  if (diff < 60) return `${diff} 秒前`;
  if (diff < 3600) return `${Math.floor(diff / 60)} 分钟前`;
  if (diff < 86400) return `${Math.floor(diff / 3600)} 小时前`;
  return `${Math.floor(diff / 86400)} 天前`;
}

function dateLine() {
  const now = new Date();
  const week = ['日', '一', '二', '三', '四', '五', '六'][now.getDay()];
  return `${now.getFullYear()}年${now.getMonth() + 1}月${now.getDate()}日 星期${week} · ${pad2(now.getHours())}:${pad2(now.getMinutes())}`;
}

function fmtValue(value, unit) {
  if (value == null || !Number.isFinite(value)) return '—';
  switch (unit) {
    case '%':
      return `${value.toFixed(1)}%`;
    case 'MiB':
      return `${value.toFixed(0)} MiB`;
    case '°C':
      return `${value.toFixed(1)} °C`;
    case 'B/s':
      return fmtBps(value);
    case 'ms':
      return fmtMs(value);
    default:
      return value.toFixed(1);
  }
}

/* ============================================================
   icons
   ============================================================ */
const ICONS = {
  server:
    '<rect x="3" y="4" width="18" height="7" rx="2"/><rect x="3" y="13" width="18" height="7" rx="2"/><path d="M7 7.5h.01M7 16.5h.01"/>',
  laptop: '<rect x="4" y="5" width="16" height="11" rx="2"/><path d="M2 19h20"/>',
  phone:
    '<rect x="7" y="2.5" width="10" height="19" rx="2.5"/><path d="M11 18.5h2"/>',
  unknown:
    '<circle cx="12" cy="12" r="9"/><path d="M12 8v4l2.5 1.5"/>',
  activity: '<path d="M3 12h4l2-7 4 14 2-7h6"/>',
  link:
    '<path d="M10 14a4 4 0 0 0 5.66 0l3-3a4 4 0 0 0-5.66-5.66l-1.5 1.5"/><path d="M14 10a4 4 0 0 0-5.66 0l-3 3a4 4 0 0 0 5.66 5.66l1.5-1.5"/>',
  shield:
    '<path d="M12 3l7 3v5c0 4.4-3 8-7 10-4-2-7-5.6-7-10V6z"/><path d="M9 12l2 2 4-4"/>',
  cpu:
    '<rect x="6" y="6" width="12" height="12" rx="2"/><rect x="9.5" y="9.5" width="5" height="5" rx="1"/><path d="M9 2v3M15 2v3M9 19v3M15 19v3M2 9h3M2 15h3M19 9h3M19 15h3"/>',
  memory:
    '<rect x="3" y="7" width="18" height="10" rx="2"/><path d="M7 17v3M12 17v3M17 17v3M7 10v4M12 10v4M17 10v4"/>',
  thermo:
    '<path d="M10 13.5V5a2 2 0 1 1 4 0v8.5a4.5 4.5 0 1 1-4 0Z"/><path d="M12 9v6"/>',
  arrow: '<path d="M7 17 17 7M9 7h8v8"/>',
  arrowLeft: '<path d="M19 12H5M11 18l-6-6 6-6"/>',
  check: '<path d="M20 6 9 17l-5-5"/>',
  alert: '<path d="M12 3 2 21h20L12 3Z"/><path d="M12 9v5M12 17.5h.01"/>',
};

function icon(name, size = 18) {
  return `<svg viewBox="0 0 24 24" width="${size}" height="${size}" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${ICONS[name] || ''}</svg>`;
}

function kindIcon(kind) {
  if (kind === 'server' || kind === 'laptop' || kind === 'phone') return kind;
  return 'unknown';
}

/* ============================================================
   state
   ============================================================ */
const state = {
  route: { view: 'overview' },
  detailId: null,
  range: '15m',
  theme: DEFAULT_THEME,
  themeMenuOpen: false,
  sidebarCollapsed: false,
  overview: null,
  devices: [],
  checks: [],
  meshTraffic: null,
  meshLatency: null,
  detail: null,
  loading: true,
  error: null,
  lastUpdated: null,
};

let chartSeq = 0;

/* ============================================================
   charts
   ============================================================ */
function nearestPoint(points, t) {
  let best = null;
  let distance = Infinity;
  for (const point of points) {
    if (!Number.isFinite(point[0]) || !Number.isFinite(point[1])) continue;
    const delta = Math.abs(point[0] - t);
    if (delta < distance) {
      distance = delta;
      best = point;
    }
  }
  return best;
}

function smoothPath(points) {
  if (!points.length) return '';
  if (points.length === 1) return `M ${points[0][0]} ${points[0][1]}`;
  if (points.length === 2) {
    return `M ${points[0][0]} ${points[0][1]} L ${points[1][0]} ${points[1][1]}`;
  }
  const tension = 0.18;
  let path = `M ${points[0][0].toFixed(2)} ${points[0][1].toFixed(2)}`;
  for (let index = 0; index < points.length - 1; index += 1) {
    const p0 = points[index - 1] || points[index];
    const p1 = points[index];
    const p2 = points[index + 1];
    const p3 = points[index + 2] || p2;
    const c1x = p1[0] + (p2[0] - p0[0]) * tension;
    const c1y = p1[1] + (p2[1] - p0[1]) * tension;
    const c2x = p2[0] - (p3[0] - p1[0]) * tension;
    const c2y = p2[1] - (p3[1] - p1[1]) * tension;
    path += ` C ${c1x.toFixed(2)} ${c1y.toFixed(2)}, ${c2x.toFixed(2)} ${c2y.toFixed(2)}, ${p2[0].toFixed(2)} ${p2[1].toFixed(2)}`;
  }
  return path;
}

function mountChart(el, options) {
  if (!el) return;
  el.innerHTML = '';
  const series = (options.series || []).filter((item) => item.points && item.points.length);
  const width = el.clientWidth || 520;
  const height = el.clientHeight || options.height || 180;

  if (!series.length) {
    el.innerHTML = `<div class="chart-empty">${esc(options.empty || '等待数据…')}</div>`;
    return;
  }

  const all = series.flatMap((item) => item.points).filter((point) => Number.isFinite(point[1]));
  if (!all.length) {
    el.innerHTML = `<div class="chart-empty">${esc(options.empty || '等待数据…')}</div>`;
    return;
  }

  const tMin = Math.min(...all.map((point) => point[0]));
  const tMax = Math.max(...all.map((point) => point[0]));
  let vMin = Number.isFinite(options.yMin) ? options.yMin : Math.min(...all.map((point) => point[1]));
  let vMax = Number.isFinite(options.yMax) ? options.yMax : Math.max(...all.map((point) => point[1]));
  if (options.zero !== false) vMin = Math.min(vMin, 0);
  if (!(vMax > vMin)) vMax = vMin + 1;
  if (options.pad && !Number.isFinite(options.yMax) && !Number.isFinite(options.yMin)) {
    const padding = (vMax - vMin) * options.pad;
    vMin -= padding;
    vMax += padding;
  }

  const showY = options.showY !== false;
  const showX = options.showX !== false;
  const padLeft = showY ? 42 : 6;
  const padRight = 8;
  const padTop = 10;
  const padBottom = showX ? 22 : 6;
  const innerW = Math.max(10, width - padLeft - padRight);
  const innerH = Math.max(10, height - padTop - padBottom);
  const x = (t) => padLeft + ((t - tMin) / Math.max(1e-9, tMax - tMin)) * innerW;
  const y = (value) => padTop + (1 - (value - vMin) / (vMax - vMin)) * innerH;

  const formatY = options.formatY || ((value) => `${Math.round(value)}`);
  const formatX = options.formatX || fmtClock;
  const uid = `chart${(chartSeq += 1)}`;
  const ticks = options.ticks ?? 3;

  let grid = '';
  for (let index = 0; index <= ticks; index += 1) {
    const value = vMin + ((vMax - vMin) * index) / ticks;
    const yPos = y(value);
    grid += `<line x1="${padLeft}" y1="${yPos.toFixed(1)}" x2="${width - padRight}" y2="${yPos.toFixed(1)}" stroke="${C.grid}" stroke-width="1"/>`;
    if (showY) {
      grid += `<text x="${padLeft - 9}" y="${(yPos + 3).toFixed(1)}" text-anchor="end">${formatY(value)}</text>`;
    }
  }

  let xLabels = '';
  if (showX) {
    const positions = [tMin, (tMin + tMax) / 2, tMax];
    const anchors = ['start', 'middle', 'end'];
    positions.forEach((value, index) => {
      xLabels += `<text x="${x(value).toFixed(1)}" y="${height - 5}" text-anchor="${anchors[index]}">${formatX(value)}</text>`;
    });
  }

  let defs = '';
  let paths = '';
  series.forEach((item, index) => {
    const points = item.points.filter(
      (point) => Number.isFinite(point[0]) && Number.isFinite(point[1]),
    );
    if (!points.length) return;
    const coordinates = points.map((point) => [x(point[0]), y(point[1])]);
    const line = smoothPath(coordinates);
    const gradientId = `${uid}-g${index}`;
    defs += `<linearGradient id="${gradientId}" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="${item.color}" stop-opacity="${item.gradient ?? 0.26}"/>
      <stop offset="100%" stop-color="${item.color}" stop-opacity="0"/>
    </linearGradient>`;
    if (item.area !== false && options.area !== false) {
      const base = y(vMin);
      const area = `${line} L ${coordinates[coordinates.length - 1][0].toFixed(1)} ${base.toFixed(1)} L ${coordinates[0][0].toFixed(1)} ${base.toFixed(1)} Z`;
      paths += `<path d="${area}" fill="url(#${gradientId})"/>`;
    }
    paths += `<path d="${line}" fill="none" stroke="${item.color}" stroke-width="${item.width ?? 2}" stroke-linecap="round" stroke-linejoin="round"${item.dashed ? ' stroke-dasharray="4 4"' : ''}/>`;
    const last = coordinates[coordinates.length - 1];
    paths += `<circle cx="${last[0].toFixed(1)}" cy="${last[1].toFixed(1)}" r="2.4" fill="${item.color}" stroke="${C.bg}" stroke-width="1.4"/>`;
  });

  const hoverDots = series
    .map(
      (item, index) =>
        `<circle class="hover-dot" data-index="${index}" r="3.4" fill="${item.color}" stroke="${C.bg}" stroke-width="1.4" opacity="0"/>`,
    )
    .join('');

  el.innerHTML = `<svg viewBox="0 0 ${width} ${height}" width="${width}" height="${height}" role="img" aria-label="${esc(options.label || '图表')}">
    <defs>${defs}</defs>
    ${grid}
    ${xLabels}
    ${paths}
    <g class="hover-layer" opacity="0">
      <line class="hover-line" y1="${padTop}" y2="${height - padBottom}" stroke="${C.gridStrong}" stroke-dasharray="3 3"/>
      ${hoverDots}
    </g>
    <rect class="hit" x="${padLeft}" y="${padTop}" width="${innerW}" height="${innerH}" fill="transparent"/>
  </svg>`;

  const wrap = el.closest('.chart-wrap');
  const tip = wrap ? wrap.querySelector('.chart-tip') : null;
  const hit = el.querySelector('.hit');
  const layer = el.querySelector('.hover-layer');
  const hoverLine = el.querySelector('.hover-line');
  const dots = $$('.hover-dot', el);

  if (hit && layer && hoverLine) {
    hit.addEventListener('mousemove', (event) => {
      const rect = el.getBoundingClientRect();
      const mouseX = event.clientX - rect.left;
      const t = tMin + ((mouseX - padLeft) / innerW) * (tMax - tMin);
      const reference = series[0].points.filter(
        (point) => Number.isFinite(point[0]) && Number.isFinite(point[1]),
      );
      const best = nearestPoint(reference, t);
      if (!best) return;
      const xPos = x(best[0]);
      hoverLine.setAttribute('x1', xPos);
      hoverLine.setAttribute('x2', xPos);

      const rows = [];
      series.forEach((item, index) => {
        const point = nearestPoint(item.points, best[0]);
        const dot = dots[index];
        if (!point || !dot) return;
        dot.setAttribute('cx', x(point[0]));
        dot.setAttribute('cy', y(point[1]));
        dot.setAttribute('opacity', '1');
        rows.push(
          `<div class="tip-row"><i style="background:${item.color}"></i>${esc(item.name)}<b>${options.formatValue ? options.formatValue(point[1], item) : fmtValue(point[1], options.unit)}</b></div>`,
        );
      });

      layer.setAttribute('opacity', '1');
      if (tip) {
        tip.innerHTML = `<div class="tip-time">${fmtTime(best[0])}</div>${rows.join('')}`;
        tip.hidden = false;
        tip.style.left = `${clamp(xPos, 60, width - 60)}px`;
        tip.style.top = `${clamp(y(best[1]), 24, height - 8)}px`;
      }
    });

    hit.addEventListener('mouseleave', () => {
      layer.setAttribute('opacity', '0');
      if (tip) tip.hidden = true;
    });
  }
}

function emptyChart(selector, text) {
  const el = $(selector);
  if (el) el.innerHTML = `<div class="chart-empty">${esc(text)}</div>`;
}

function latencyWidth(ms) {
  if (ms == null || !Number.isFinite(ms)) return 0;
  const value = clamp(ms, 0.1, 100);
  return clamp(((Math.log10(value) + 1) / 3) * 100, 2, 100);
}

function latencyTone(ms) {
  if (ms == null) return '';
  if (ms > 250) return 'bad';
  if (ms > 100) return 'warn';
  return '';
}

/* ============================================================
   small views
   ============================================================ */
function statusPill(status) {
  const map = {
    online: ['在线', 'ok'],
    degraded: ['降级', 'warn'],
    offline: ['离线', 'bad'],
  };
  const [label, tone] = map[status] || map.offline;
  return `<span class="pill ${tone}"><i></i>${label}</span>`;
}

function statusColor(status) {
  if (status === 'online') return C.green;
  if (status === 'degraded') return C.amber;
  return C.faint;
}

function kpiTile({ label, value, unit = '', sub, iconName, tint }) {
  return `<article class="card kpi">
    <div class="kpi-top">
      <span class="kpi-label">${esc(label)}</span>
      <span class="kpi-icon" style="--tint:${tint}">${icon(iconName, 16)}</span>
    </div>
    <div class="kpi-value">${value}${unit ? `<small>${esc(unit)}</small>` : ''}</div>
    <p class="kpi-sub">${esc(sub)}</p>
  </article>`;
}

function deviceCard(device) {
  const link = device.link;
  const local = Boolean(link && link.local);
  const offline = device.status === 'offline';
  const latency = offline ? '离线' : local ? '本机' : fmtMs(link && link.latency_ms);

  let sub = '仅链路数据';
  if (offline) {
    sub = `最后在线 ${fmtRelative(device.last_seen)}`;
  } else if (local) {
    sub = '本机节点 · 无路径延迟';
  } else if (link) {
    sub = `${link.loss_pct != null ? `${link.loss_pct.toFixed(1)}% 丢包` : '丢包 —'} · ${(link.tunnel || '—').toUpperCase()}`;
  }

  const agent = device.agent || {};
  const memPercent =
    agent.available && agent.mem_used_mib != null && agent.mem_total_mib
      ? (agent.mem_used_mib / agent.mem_total_mib) * 100
      : null;

  const gauges = agent.available
    ? `<div class="gauge"><span>CPU</span><div class="bar"><i style="width:${clamp(agent.cpu_percent ?? 0, 0, 100)}%"></i></div><b>${agent.cpu_percent != null ? `${Math.round(agent.cpu_percent)}%` : '—'}</b></div>
       <div class="gauge"><span>内存</span><div class="bar mem"><i style="width:${clamp(memPercent ?? 0, 0, 100)}%"></i></div><b>${agent.mem_used_mib != null ? fmtGiBShort(agent.mem_used_mib) : '—'}</b></div>`
    : `<div class="device-note">${agent.error ? 'Agent 不可达' : '未安装采集器'}<br/>仅显示 EasyTier 链路数据</div>`;

  const dots = (device.checks || [])
    .slice(0, 8)
    .map((check) => `<i class="${check.success ? '' : 'bad'}"></i>`)
    .join('');

  return `<article class="device-card ${offline ? 'offline' : ''}" data-device="${esc(device.id)}" role="link" tabindex="0" aria-label="${esc(device.name)} 详情">
    <header class="device-head">
      <span class="device-icon ${esc(device.kind)}">${icon(kindIcon(device.kind), 20)}</span>
      <div class="device-id"><h3>${esc(device.name)}</h3><p>${esc(device.role)}</p></div>
      ${statusPill(device.status)}
    </header>
    <div class="device-body">
      <div class="device-lat">
        <span class="label">${local ? '本机节点' : '路径延迟'}</span>
        <strong>${latency}</strong>
        <span class="device-lat-sub">${esc(sub)}</span>
      </div>
      <div class="device-gauges">${gauges}</div>
    </div>
    <footer class="device-foot">
      <span class="ip">${esc(device.mesh_ip || '—')}</span>
      <span class="check-dots">${dots}</span>
      <span class="details">详情 ${icon('arrow', 12)}</span>
    </footer>
  </article>`;
}

function sortedDevices() {
  return [...state.devices].sort(
    (a, b) => Number(b.online) - Number(a.online) || a.name.localeCompare(b.name, 'zh'),
  );
}

function deviceRow(device) {
  const link = device.link || {};
  const agent = device.agent || {};
  const offline = device.status === 'offline';
  const local = Boolean(link.local);
  const latency = offline ? '离线' : local ? '本机' : fmtMs(link.latency_ms);
  const cpu =
    agent.available && agent.cpu_percent != null
      ? clamp(agent.cpu_percent, 0, 100)
      : null;
  const memPercent =
    agent.available && agent.mem_used_mib != null && agent.mem_total_mib
      ? clamp((agent.mem_used_mib / agent.mem_total_mib) * 100, 0, 100)
      : null;
  const checks = (device.checks || []).slice(0, 6);
  const dots = checks.length
    ? checks
        .map((check) => `<i class="${check.success ? '' : 'bad'}"></i>`)
        .join('')
    : '<span class="faint">—</span>';

  return `<button class="device-row ${offline ? 'offline' : ''}" type="button" data-device="${esc(device.id)}" aria-label="${esc(device.name)} 详情">
    <span class="row-id">
      <span class="device-icon ${esc(device.kind)}">${icon(kindIcon(device.kind), 17)}</span>
      <span class="row-name"><strong>${esc(device.name)}</strong><small>${esc(device.role)} · ${esc(device.mesh_ip || '—')}</small></span>
    </span>
    ${statusPill(device.status)}
    <span class="row-lat">${latency}</span>
    <span class="row-meter cpu">
      <span class="row-meter-label">CPU ${cpu == null ? '—' : `${Math.round(cpu)}%`}</span>
      <span class="row-bar"><i style="width:${cpu ?? 0}%"></i></span>
    </span>
    <span class="row-meter mem">
      <span class="row-meter-label">内存 ${memPercent == null ? '—' : `${Math.round(memPercent)}%`}</span>
      <span class="row-bar mem"><i style="width:${memPercent ?? 0}%"></i></span>
    </span>
    <span class="row-checks" title="${checks.length ? `最近 ${checks.length} 项检查` : '暂无检查项'}">${dots}</span>
    <span class="row-arrow">${icon('arrow', 13)}</span>
  </button>`;
}

function deviceRows(devices) {
  if (!devices.length) return '<div class="check-empty">暂无设备</div>';
  return `<div class="device-rows">${devices.map(deviceRow).join('')}</div>`;
}

function linkCard(devices, overview) {
  const latencySeries = (state.meshLatency && state.meshLatency.series) || [];
  const palette = [C.cyan, C.green, C.amber, C.pink, C.violet];
  const legend = latencySeries.length
    ? `<div class="legend">${latencySeries
        .map(
          (item, index) =>
            `<span><i style="background:${item.id === 'relay' ? C.violet : palette[index % palette.length]}"></i>${esc(item.name)}</span>`,
        )
        .join('')}</div>`
    : '';

  const rows = devices
    .map((device) => {
      const local = Boolean(device.link && device.link.local);
      const offline = device.status === 'offline';
      let width = 0;
      let tone = '';
      let value = '—';
      if (offline) {
        value = '<span class="latency-value offline">离线</span>';
      } else if (local) {
        value = '<span class="latency-value">本机</span>';
      } else {
        const ms = device.link && device.link.latency_ms;
        width = latencyWidth(ms);
        tone = latencyTone(ms);
        value = `<span class="latency-value">${fmtMs(ms)}</span>`;
      }
      return `<div class="latency-row">
        <span class="latency-name"><span class="dot" style="background:${statusColor(device.status)}"></span>${esc(device.name)}</span>
        <span class="latency-track"><span class="latency-fill ${tone}" style="width:${width}%"></span></span>
        ${value}
      </div>`;
    })
    .join('');

  const relay =
    overview.relay_latency_ms != null
      ? `<div class="latency-row">
          <span class="latency-name"><span class="dot" style="background:${C.violet}"></span>公共中继<span class="relay-tag">RELAY</span></span>
          <span class="latency-track"><span class="latency-fill" style="width:${latencyWidth(overview.relay_latency_ms)}%"></span></span>
          <span class="latency-value">${fmtMs(overview.relay_latency_ms)}</span>
        </div>`
      : '';

  return `<div class="card-head">
      <div><h2>链路质量</h2><p>EasyTier 路径延迟 · 对数刻度</p></div>
      ${legend}
    </div>
    <div class="latency-scale"><span>0.1 ms</span><span>1 ms</span><span>10 ms</span><span>100 ms</span></div>
    ${rows}
    ${relay}
    <div class="chart-wrap">
      <div class="chart" id="link-latency-chart" style="height:220px"></div>
      <div class="chart-tip" hidden></div>
    </div>
    <div class="metric-sub"><span>路径延迟 · 最近 15 分钟</span></div>`;
}

function linkTable(devices) {
  const rows = devices
    .map((device) => {
      const link = device.link || {};
      const offline = device.status === 'offline';
      const local = Boolean(link.local);
      const latency = offline ? '离线' : local ? '本机' : fmtMs(link.latency_ms);
      return `<div class="link-row">
        <span class="link-name"><span class="dot" style="background:${statusColor(device.status)}"></span>${esc(device.name)}</span>
        <span class="strong">${latency}</span>
        <span>${link.loss_pct != null ? `${link.loss_pct.toFixed(1)}%` : '—'}</span>
        <span class="link-col-tunnel">${link.tunnel ? esc(link.tunnel.toUpperCase()) : '—'}</span>
        <span class="link-col-extra">${esc(link.nat || '—')}</span>
        <span class="link-col-extra">${link.rx_bytes != null ? fmtBytes(link.rx_bytes) : '—'}</span>
        <span class="link-col-extra">${link.tx_bytes != null ? fmtBytes(link.tx_bytes) : '—'}</span>
        <span class="link-col-extra">${esc(link.version || '—')}</span>
      </div>`;
    })
    .join('');

  return `<div class="link-row head">
      <span>设备</span><span>延迟</span><span>丢包</span><span class="link-col-tunnel">隧道</span>
      <span class="link-col-extra">NAT</span><span class="link-col-extra">接收</span><span class="link-col-extra">发送</span><span class="link-col-extra">版本</span>
    </div>${rows}`;
}

function addDeviceCard() {
  return `<article class="device-card add-card">
    <div class="add-mark">+</div>
    <h3>接入更多设备</h3>
    <p>Mac、手机加入 EasyTier 后会自动出现在这里，无需安装采集器。</p>
    <span class="add-tag">EasyTier 自动发现</span>
  </article>`;
}

function deviceNameOf(id) {
  const device = state.devices.find((item) => item.id === id);
  return device ? device.name : id;
}

function checksMarkup(checks, options = {}) {
  const groupOrder = ['mesh', 'services', 'internet'];
  const groupLabels = { mesh: 'MESH 节点', services: '服务端口', internet: '公网' };
  const sorted = [...checks].sort((a, b) => {
    const groupDelta = groupOrder.indexOf(a.group) - groupOrder.indexOf(b.group);
    if (groupDelta !== 0) return groupDelta;
    return Number(a.success) - Number(b.success) || a.id.localeCompare(b.id);
  });

  let html = '';
  for (const group of groupOrder) {
    const list = sorted.filter((check) => check.group === group);
    if (!list.length) continue;
    html += `<li class="check-group">${groupLabels[group] || group}</li>`;
    for (const check of list) {
      const name = check.device_id
        ? `${options.deviceName || deviceNameOf(check.device_id)} · ${check.label}`
        : check.label;
      const sub = check.device_id ? groupLabels[group] || check.label : '检查 · 24h';
      const uptime = check.uptime_24h;
      const width = uptime == null ? 0 : clamp(uptime * 100, 0, 100);
      const failures = check.condition_failures && check.condition_failures.length
        ? ` title="${esc(check.condition_failures.join('；'))}"`
        : '';
      html += `<li class="check-row ${check.success ? '' : 'bad'}"${failures}>
        <span class="state-dot"></span>
        <div class="check-name"><strong>${esc(name)}</strong><span>${esc(sub)}</span></div>
        <span class="check-target mono">${esc(check.target || '—')}</span>
        <span class="check-lat">${check.latency_ms != null ? fmtMs(check.latency_ms) : '—'}</span>
        <span class="uptime-track"><i style="width:${width}%"></i></span>
        <span class="check-uptime">${uptime == null ? '—' : pctRatio(uptime, 2)}</span>
      </li>`;
    }
  }
  return html;
}

function checksCard(checks, options = {}) {
  const up = checks.filter((check) => check.success).length;
  return `<div class="card-head">
      <div><h2>${esc(options.title || '检查项')}</h2><p>${esc(options.subtitle || 'lantel 检查 · 最近一次结果')}</p></div>
      <span class="check-summary"><b>${up}</b> / ${checks.length} 通过</span>
    </div>
    ${checks.length ? `<ul class="check-list">${checksMarkup(checks, options)}</ul>` : '<div class="check-empty">暂无检查项</div>'}`;
}

function groupStats(checks) {
  const definitions = [
    { key: 'mesh', label: 'Mesh 节点', color: C.cyan },
    { key: 'services', label: '服务端口', color: C.green },
    { key: 'internet', label: '公网', color: C.violet },
  ];
  return definitions
    .map((definition) => {
      const list = checks.filter((check) => check.group === definition.key);
      const values = list.map((check) => check.uptime_24h).filter((value) => value != null);
      const uptime = values.length ? values.reduce((sum, value) => sum + value, 0) / values.length : null;
      return { ...definition, uptime, count: list.length };
    })
    .filter((group) => group.count > 0);
}

function lastValue(points) {
  if (!points || !points.length) return null;
  return points[points.length - 1][1];
}

/* ============================================================
   overview
   ============================================================ */
function renderOverview(view) {
  const overview = state.overview;
  if (!overview) {
    view.innerHTML = skeleton();
    return;
  }

  const devices = sortedDevices();
  const checks = state.checks || [];
  const groups = groupStats(checks);
  const traffic = state.meshTraffic || { rx: [], tx: [] };
  const rxNow = lastValue(traffic.rx);
  const txNow = lastValue(traffic.tx);

  view.innerHTML = `
    <section class="kpis">
      ${kpiTile({
        label: '在线设备',
        value: `${overview.devices.online}<small>/ ${overview.devices.total}</small>`,
        sub:
          overview.devices.online === overview.devices.total
            ? 'Mesh 节点全部在线'
            : `${overview.devices.total - overview.devices.online} 台离线`,
        iconName: 'server',
        tint: C.cyan,
      })}
      ${kpiTile({
        label: '检查通过',
        value: `${overview.checks.up}<small>/ ${overview.checks.total}</small>`,
        sub: overview.checks.failing ? `${overview.checks.failing} 项异常` : '全部检查通过',
        iconName: 'shield',
        tint: C.green,
      })}
      ${kpiTile({
        label: '24h 可用率',
        value: pctRatio(overview.availability_24h, 2),
        sub: '检查平均',
        iconName: 'activity',
        tint: C.violet,
      })}
      ${kpiTile({
        label: '平均链路延迟',
        value: fmtMs(overview.avg_mesh_latency_ms),
        sub: `公共中继 ${fmtMs(overview.relay_latency_ms)}`,
        iconName: 'link',
        tint: C.pink,
      })}
    </section>

    <section class="split">
      <article class="card chart-card">
        <div class="card-head">
          <div><h2>Mesh 流量</h2><p>所有节点 · 最近 15 分钟</p></div>
          <div class="legend">
            <span><i style="background:${C.cyan}"></i>下行 <b>${fmtBps(rxNow)}</b></span>
            <span><i style="background:${C.green}"></i>上行 <b>${fmtBps(txNow)}</b></span>
          </div>
        </div>
        <div class="chart-wrap">
          <div class="chart" id="mesh-chart" style="height:200px"></div>
          <div class="chart-tip" hidden></div>
        </div>
      </article>

      <article class="card availability">
        <div class="card-head">
          <div><h2>可用率</h2><p>过去 24 小时 · 所有检查平均</p></div>
        </div>
        <div class="donut-wrap" id="avail-donut"></div>
        <ul class="legend-list">
          ${groups
            .map(
              (group) =>
                `<li><span><i style="background:${group.color}"></i>${esc(group.label)}</span><b>${pctRatio(group.uptime, 2)}</b></li>`,
            )
            .join('')}
        </ul>
      </article>
    </section>

    <section class="section">
      <div class="section-head">
        <h2>设备</h2>
        <p>${overview.devices.online} / ${overview.devices.total} 台在线 · 点击查看详情</p>
        <a class="section-link" href="#/devices">全部设备 ${icon('arrow', 12)}</a>
      </div>
      <div class="card device-strip">${deviceRows(devices)}</div>
    </section>
  `;

  paintOverviewCharts();
}

function paintOverviewCharts() {
  const traffic = state.meshTraffic || { rx: [], tx: [] };
  mountChart($('#mesh-chart'), {
    series: [
      { name: '下行', color: C.cyan, points: traffic.rx, gradient: 0.22 },
      { name: '上行', color: C.green, points: traffic.tx, area: false, width: 1.5, dashed: true },
    ],
    unit: 'B/s',
    formatY: fmtBpsShort,
    zero: true,
    label: 'Mesh 流量',
  });

  paintDonut(state.overview ? state.overview.availability_24h : null);
}

function paintLinkChart() {
  const latencySeries = (state.meshLatency && state.meshLatency.series) || [];
  const palette = [C.cyan, C.green, C.amber, C.pink, C.violet];
  mountChart($('#link-latency-chart'), {
    series: latencySeries.map((item, index) => ({
      name: item.name,
      color: item.id === 'relay' ? C.violet : palette[index % palette.length],
      points: item.points,
      area: false,
      width: item.id === 'relay' ? 1.4 : 2,
      dashed: item.id === 'relay',
    })),
    unit: 'ms',
    zero: false,
    pad: 0.15,
    formatY: (value) => value.toFixed(1),
    empty: '链路延迟正在采集…',
    label: '路径延迟',
  });
}

function paintDonut(ratio) {
  const el = $('#avail-donut');
  if (!el) return;
  const percent = ratio == null ? null : clamp(ratio * 100, 0, 100);
  const radius = 68;
  const circumference = 2 * Math.PI * radius;
  const dash = percent == null ? '0' : ((circumference * percent) / 100).toFixed(2);
  const value = percent == null ? '—' : `${percent.toFixed(2)}<small>%</small>`;
  el.innerHTML = `<svg class="donut" viewBox="0 0 180 180" role="img" aria-label="可用率">
    <defs>
      <linearGradient id="donut-grad" x1="0" y1="0" x2="1" y2="1">
        <stop offset="0%" stop-color="${C.green}"/>
        <stop offset="100%" stop-color="${C.cyan}"/>
      </linearGradient>
    </defs>
    <circle class="donut-track" cx="90" cy="90" r="${radius}"/>
    <circle class="donut-value" cx="90" cy="90" r="${radius}" transform="rotate(-90 90 90)" stroke="url(#donut-grad)" stroke-dasharray="${dash} ${circumference.toFixed(2)}"/>
  </svg>
  <div class="donut-center"><strong>${value}</strong><span>整体可用率</span></div>`;
}

/* ============================================================
   pages
   ============================================================ */
function renderDevicesPage(view) {
  if (!state.overview) {
    view.innerHTML = skeleton();
    return;
  }

  const devices = sortedDevices();
  const online = devices.filter((device) => device.status !== 'offline').length;
  view.innerHTML = `
    <section class="section">
      <div class="section-head">
        <h2>全部设备</h2>
        <p>${online} / ${devices.length} 台在线 · EasyTier 自动发现</p>
      </div>
      <div class="device-grid">${devices.map(deviceCard).join('')}${devices.length <= 2 ? addDeviceCard() : ''}</div>
    </section>`;
}

function renderLinkPage(view) {
  if (!state.overview) {
    view.innerHTML = skeleton();
    return;
  }

  const devices = sortedDevices();
  view.innerHTML = `
    <section class="section">
      <article class="card link-wide">${linkCard(devices, state.overview)}</article>
    </section>
    <section class="section">
      <article class="card">
        <div class="card-head">
          <div><h2>链路明细</h2><p>所有已知节点 · 实时隧道状态</p></div>
        </div>
        <div class="link-table">${linkTable(devices)}</div>
      </article>
    </section>`;
  paintLinkChart();
}

function renderChecksPage(view) {
  if (!state.overview) {
    view.innerHTML = skeleton();
    return;
  }

  const checks = state.checks || [];
  const up = checks.filter((check) => check.success).length;
  const failing = checks.length - up;
  const latencies = checks
    .map((check) => check.latency_ms)
    .filter((value) => Number.isFinite(value));
  const avgLatency = latencies.length
    ? latencies.reduce((sum, value) => sum + value, 0) / latencies.length
    : null;

  view.innerHTML = `
    <section class="kpis">
      ${kpiTile({
        label: '检查通过',
        value: `${up}<small>/ ${checks.length}</small>`,
        sub: failing ? `${failing} 项异常` : '全部检查通过',
        iconName: 'shield',
        tint: C.green,
      })}
      ${kpiTile({
        label: '异常检查',
        value: `${failing}`,
        sub: failing ? '请查看下方详情' : '暂无异常',
        iconName: 'alert',
        tint: failing ? C.red : C.green,
      })}
      ${kpiTile({
        label: '24h 可用率',
        value: pctRatio(state.overview.availability_24h, 2),
        sub: '检查平均',
        iconName: 'activity',
        tint: C.violet,
      })}
      ${kpiTile({
        label: '平均检查延迟',
        value: fmtMs(avgLatency),
        sub: '最近一次结果',
        iconName: 'link',
        tint: C.cyan,
      })}
    </section>
    <article class="card checks-page-card">
      ${checksCard(checks, {
        title: '全部检查',
        subtitle: 'TCP / HTTP · 最近一次结果与 24h 可用率',
      })}
    </article>`;
}

/* ============================================================
   detail
   ============================================================ */
function statBlock(label, value) {
  return `<div class="stat"><span class="label">${esc(label)}</span><strong>${esc(value)}</strong></div>`;
}

function infoRow(label, value, mono = false) {
  return `<div class="info-row"><span>${esc(label)}</span><b class="${mono ? 'mono' : ''}">${esc(value)}</b></div>`;
}

function rssiRangeLabel(range) {
  return { '15m': '最近 15 分钟', '1h': '最近 1 小时', '6h': '最近 6 小时' }[range] || '最近 15 分钟';
}

function linkSummaryCard(device, series, span) {
  const link = device.link;
  const local = Boolean(link && link.local);
  const emptyMessage =
    device.status === 'offline'
      ? '设备离线，无链路数据'
      : local
        ? '本机节点，不记录路径延迟'
        : '链路延迟正在采集…';
  const latencyBlock = series.latency
    ? `<div class="chart-wrap">
         <div class="chart metric-chart" id="latency-chart"></div>
         <div class="chart-tip" hidden></div>
       </div>`
    : `<div class="chart-empty" style="height:100px">${esc(emptyMessage)}</div>`;

  return `<article class="card ${span}">
    <div class="metric-head">
      <div><h3>链路质量</h3><p>EasyTier${link && link.version ? ` · v${esc(link.version)}` : ''}</p></div>
      ${statusPill(device.status)}
    </div>
    <div class="stat-grid">
      ${statBlock('路径延迟', local ? '本机' : fmtMs(link && link.latency_ms))}
      ${statBlock('丢包率', link && link.loss_pct != null ? `${link.loss_pct.toFixed(1)}%` : '—')}
      ${statBlock('隧道', link && link.tunnel ? link.tunnel.toUpperCase() : '—')}
      ${statBlock('NAT', link && link.nat ? link.nat : '—')}
      ${statBlock('接收', link && link.rx_bytes != null ? fmtBytes(link.rx_bytes) : '—')}
      ${statBlock('发送', link && link.tx_bytes != null ? fmtBytes(link.tx_bytes) : '—')}
    </div>
    ${latencyBlock}
  </article>`;
}

function cpuCard(device, series, rangeLabel) {
  const agent = device.agent;
  return `<article class="card span-4">
    <div class="metric-head">
      <div><h3>CPU 使用率</h3><p>${esc(rangeLabel)}</p></div>
      <div class="metric-value">${agent.cpu_percent != null ? agent.cpu_percent.toFixed(1) : '—'}<small>%</small></div>
    </div>
    <div class="chart-wrap">
      <div class="chart metric-chart" id="cpu-chart"></div>
      <div class="chart-tip" hidden></div>
    </div>
    <div class="metric-sub"><span>${agent.cores ? `${agent.cores} 核` : ''}</span><span>系统 + 用户</span></div>
  </article>`;
}

function memoryCard(device, series, rangeLabel) {
  const agent = device.agent;
  const percent =
    agent.mem_used_mib != null && agent.mem_total_mib
      ? (agent.mem_used_mib / agent.mem_total_mib) * 100
      : null;
  return `<article class="card span-4">
    <div class="metric-head">
      <div><h3>内存</h3><p>${esc(rangeLabel)}</p></div>
      <div class="metric-value">${percent != null ? percent.toFixed(0) : '—'}<small>%</small></div>
    </div>
    <div class="chart-wrap">
      <div class="chart metric-chart" id="memory-chart"></div>
      <div class="chart-tip" hidden></div>
    </div>
    <div class="metric-sub"><span>${agent.mem_used_mib != null ? fmtGiB(agent.mem_used_mib) : '—'} / ${agent.mem_total_mib != null ? fmtGiB(agent.mem_total_mib) : '—'}</span></div>
  </article>`;
}

function temperatureCard(device, series, rangeLabel) {
  const agent = device.agent;
  return `<article class="card span-4">
    <div class="metric-head">
      <div><h3>温度</h3><p>${esc(rangeLabel)} · CPU 封装</p></div>
      <div class="metric-value">${agent.temp_c != null ? agent.temp_c.toFixed(1) : '—'}<small>°C</small></div>
    </div>
    <div class="chart-wrap">
      <div class="chart metric-chart" id="temp-chart"></div>
      <div class="chart-tip" hidden></div>
    </div>
    <div class="metric-sub"><span>${agent.temp_c != null ? '传感器正常' : '未发现温度传感器'}</span></div>
  </article>`;
}

function networkCard(device, series, rangeLabel) {
  const data = series.network;
  const rxNow = data ? lastValue(data.rx) : null;
  const txNow = data ? lastValue(data.tx) : null;
  return `<article class="card span-8">
    <div class="card-head">
      <div><h3>Mesh 流量</h3><p>${esc(rangeLabel)} · net.easytier0</p></div>
      <div class="legend">
        <span><i style="background:${C.cyan}"></i>下行 <b>${fmtBps(rxNow)}</b></span>
        <span><i style="background:${C.green}"></i>上行 <b>${fmtBps(txNow)}</b></span>
      </div>
    </div>
    <div class="chart-wrap">
      <div class="chart" id="net-chart" style="height:150px"></div>
      <div class="chart-tip" hidden></div>
    </div>
  </article>`;
}

function infoCard(device, span) {
  const agent = device.agent || {};
  const link = device.link || {};
  const hasAgent = Boolean(agent.available);
  return `<article class="card ${span}">
    <div class="metric-head"><div><h3>系统信息</h3><p>采集器状态</p></div></div>
    <div class="info-list">
      ${infoRow('操作系统', hasAgent ? agent.os || '—' : '—')}
      ${infoRow('CPU 核心', hasAgent && agent.cores != null ? agent.cores : '—')}
      ${infoRow('内存总量', hasAgent && agent.mem_total_mib != null ? fmtGiB(agent.mem_total_mib) : '—')}
      ${infoRow('系统运行', hasAgent && agent.uptime_secs != null ? fmtUptime(agent.uptime_secs) : '—')}
      ${infoRow(`磁盘 ${agent.disk_mount || ''}`.trim(), hasAgent && agent.disk_used_mib != null && agent.disk_total_mib != null ? `${fmtGiB(agent.disk_used_mib)} / ${fmtGiB(agent.disk_total_mib)}` : '—')}
      ${infoRow('Mesh IP', device.mesh_ip || '—', true)}
      ${infoRow('EasyTier', link.version || '—')}
      ${infoRow('采集更新', hasAgent && agent.updated_at ? fmtRelative(agent.updated_at) : '—')}
    </div>
    ${hasAgent ? '' : `<div class="metric-sub">${agent.error ? 'Agent 不可达' : '未安装采集器'}，仅显示 EasyTier 链路数据</div>`}
  </article>`;
}

function renderDetail(view) {
  const detail = state.detail;
  if (!detail || !detail.device) {
    if (state.loading) {
      view.innerHTML = skeleton();
    } else {
      view.innerHTML = `<div class="card empty-state">
        <h2>设备不存在</h2>
        <p>它可能已从 mesh 中移除</p>
        <a class="btn" href="#/devices">返回设备</a>
      </div>`;
    }
    return;
  }

  const device = detail.device;
  const series = detail.series || {};
  const rangeLabel = rssiRangeLabel(detail.range || state.range);
  const hasAgent = Boolean(device.agent && device.agent.available);

  const checksArticle = (span) => {
    if (!device.checks || !device.checks.length) return '';
    return `<article class="card ${span}" id="checks">
      ${checksCard(device.checks, {
        title: '检查项',
        subtitle: '该设备的检查',
        deviceName: device.name,
      })}
    </article>`;
  };

  const grid = hasAgent
    ? `${linkSummaryCard(device, series, 'span-4')}
       ${cpuCard(device, series, rangeLabel)}
       ${memoryCard(device, series, rangeLabel)}
       ${temperatureCard(device, series, rangeLabel)}
       ${networkCard(device, series, rangeLabel)}
       ${checksArticle('span-8')}
       ${infoCard(device, 'span-4')}`
    : `${linkSummaryCard(device, series, 'span-8')}
       ${infoCard(device, 'span-4')}
       ${checksArticle('span-12')}`;

  view.innerHTML = `
    <a class="back" href="#/devices">${icon('arrowLeft', 14)} 设备</a>
    <header class="detail-head">
      <span class="device-icon ${esc(device.kind)}">${icon(kindIcon(device.kind), 22)}</span>
      <div>
        <h2>${esc(device.name)}</h2>
        <p>${esc(device.role)}${device.mesh_ip ? ` · ${esc(device.mesh_ip)}` : ''}</p>
      </div>
      ${statusPill(device.status)}
      <div class="range-pills">
        ${['15m', '1h', '6h']
          .map(
            (range) =>
              `<button type="button" data-range="${range}" class="${state.range === range ? 'active' : ''}">${range === '15m' ? '15 分钟' : range === '1h' ? '1 小时' : '6 小时'}</button>`,
          )
          .join('')}
      </div>
    </header>

    <div class="detail-grid">${grid}</div>
  `;

  paintDetailCharts(device, series, rangeLabel);
}

function paintDetailCharts(device, series, rangeLabel) {
  const agent = device.agent || {};
  const totalMem = agent.mem_total_mib;

  if (series.cpu) {
    const peak = Math.max(...series.cpu.points.map((point) => point[1]).filter(Number.isFinite), 0);
    const cpuMax = Math.max(10, Math.ceil((peak * 1.25) / 5) * 5);
    mountChart($('#cpu-chart'), {
      series: [{ name: 'CPU', color: C.cyan, points: series.cpu.points, gradient: 0.24 }],
      unit: '%',
      zero: true,
      yMax: cpuMax,
      formatY: (value) => `${Math.round(value)}%`,
      label: 'CPU 使用率',
    });
  } else {
    emptyChart('#cpu-chart', '等待数据…');
  }

  if (series.memory) {
    const peak = Math.max(...series.memory.points.map((point) => point[1]).filter(Number.isFinite), 0);
    const scaled = Math.max(256, Math.ceil((peak * 1.25) / 256) * 256);
    const memMax = totalMem ? Math.min(scaled, totalMem) : scaled;
    mountChart($('#memory-chart'), {
      series: [{ name: '已用', color: C.violet, points: series.memory.points, gradient: 0.24 }],
      unit: 'MiB',
      zero: true,
      yMax: memMax,
      formatY: (value) =>
        memMax > 2048 ? `${(value / 1024).toFixed(0)}G` : `${Math.round(value)}M`,
      label: '内存使用',
    });
  } else {
    emptyChart('#memory-chart', '等待数据…');
  }

  if (series.temperature) {
    mountChart($('#temp-chart'), {
      series: [{ name: '温度', color: C.amber, points: series.temperature.points, gradient: 0.22 }],
      unit: '°C',
      zero: false,
      pad: 0.08,
      formatY: (value) => `${value.toFixed(1)}°`,
      label: '温度',
    });
  } else {
    emptyChart('#temp-chart', '未发现温度数据');
  }

  if (series.network) {
    mountChart($('#net-chart'), {
      series: [
        { name: '下行', color: C.cyan, points: series.network.rx, gradient: 0.2 },
        { name: '上行', color: C.green, points: series.network.tx, area: false, width: 1.5, dashed: true },
      ],
      unit: 'B/s',
      zero: true,
      formatY: fmtBpsShort,
      label: 'Mesh 流量',
    });
  } else {
    emptyChart('#net-chart', '等待流量数据…');
  }

  const latencyEl = $('#latency-chart');
  if (latencyEl) {
    if (series.latency) {
      mountChart(latencyEl, {
        series: [{ name: '路径延迟', color: C.cyan, points: series.latency.points, gradient: 0.2 }],
        unit: 'ms',
        zero: false,
        pad: 0.15,
        formatY: (value) => value.toFixed(1),
        label: '路径延迟',
      });
    } else {
      const message =
        device.status === 'offline'
          ? '设备离线，无链路数据'
          : device.link && device.link.local
            ? '本机节点，不记录路径延迟'
            : '链路延迟正在采集…';
      emptyChart('#latency-chart', message);
    }
  }
}

/* ============================================================
   appearance
   ============================================================ */
function themeById(id) {
  return THEMES.find((theme) => theme.id === id) || THEMES[0];
}

function renderThemeList() {
  const list = document.getElementById('theme-list');
  if (!list) return;
  list.setAttribute('role', 'menu');
  list.innerHTML = THEMES.map(
    (theme) => `<button class="theme-item ${theme.id === state.theme ? 'active' : ''}" type="button" role="menuitemradio" aria-checked="${theme.id === state.theme}" data-theme-id="${theme.id}">
      <span class="theme-swatches">${theme.swatches
        .map((color) => `<i class="theme-swatch" style="background:${color}"></i>`)
        .join('')}</span>
      <span class="name">${esc(theme.name)}</span>
      <span class="check">${theme.id === state.theme ? icon('check', 14) : ''}</span>
    </button>`,
  ).join('');
}

function setTheme(id, options = {}) {
  const { persist = true, rerender = true } = options;
  const theme = themeById(id);
  state.theme = theme.id;
  document.documentElement.dataset.theme = theme.id;
  if (persist) {
    try {
      localStorage.setItem(THEME_KEY, theme.id);
    } catch (error) {
      /* private mode / blocked storage */
    }
    if (new URLSearchParams(location.search).has('theme')) {
      try {
        const url = new URL(location.href);
        url.searchParams.delete('theme');
        history.replaceState(null, '', url);
      } catch (error) {
        /* history not available */
      }
    }
  }
  const meta = document.getElementById('theme-color');
  if (meta) meta.setAttribute('content', theme.base);
  $$('[data-theme-toggle]').forEach((button) => {
    button.title = `主题 · ${theme.name}`;
    button.setAttribute('aria-label', `切换主题，当前 ${theme.name}`);
  });
  refreshColors();
  renderThemeList();
  if (rerender) render();
}

function openThemeMenu(anchor) {
  const menu = $('#theme-menu');
  if (!menu || !anchor) return;
  renderThemeList();
  menu.hidden = false;
  state.themeMenuOpen = true;
  const rect = anchor.getBoundingClientRect();
  const menuRect = menu.getBoundingClientRect();
  const gutter = 12;
  let left = rect.left + rect.width - menuRect.width;
  left = clamp(left, gutter, Math.max(gutter, window.innerWidth - menuRect.width - gutter));
  let top = rect.bottom + 8;
  if (top + menuRect.height > window.innerHeight - gutter) {
    top = rect.top - menuRect.height - 8;
  }
  top = clamp(top, gutter, Math.max(gutter, window.innerHeight - menuRect.height - gutter));
  menu.style.left = `${Math.round(left)}px`;
  menu.style.top = `${Math.round(top)}px`;
  $$('[data-theme-toggle]').forEach((button) => button.setAttribute('aria-expanded', 'true'));
}

function closeThemeMenu() {
  const menu = $('#theme-menu');
  if (!menu || menu.hidden) return;
  menu.hidden = true;
  state.themeMenuOpen = false;
  $$('[data-theme-toggle]').forEach((button) => button.setAttribute('aria-expanded', 'false'));
}

function toggleThemeMenu(anchor) {
  if (state.themeMenuOpen) closeThemeMenu();
  else openThemeMenu(anchor);
}

function applySidebarCollapsed(collapsed, options = {}) {
  const { persist = true } = options;
  const next = Boolean(collapsed);
  state.sidebarCollapsed = next;
  document.body.classList.toggle('sidebar-collapsed', next);
  const button = $('#collapse-btn');
  if (button) {
    const label = next ? '展开侧栏' : '收起侧栏';
    button.title = label;
    button.setAttribute('aria-label', label);
    button.setAttribute('aria-expanded', String(!next));
    const text = button.querySelector('span');
    if (text) text.textContent = next ? '展开' : '收起';
  }
  if (persist) {
    try {
      localStorage.setItem(SIDEBAR_KEY, next ? '1' : '0');
    } catch (error) {
      /* private mode / blocked storage */
    }
  }
}

/* ============================================================
   chrome
   ============================================================ */
function setSource(id, ok) {
  const el = document.getElementById(id);
  if (!el) return;
  el.classList.remove('ok', 'bad');
  if (ok === true) el.classList.add('ok');
  else if (ok === false) el.classList.add('bad');
}

function updateSidebar() {
  const side = $('#side-mesh');
  const overview = state.overview;
  if (!side) return;

  if (!overview) {
    side.innerHTML = `<div class="side-label">MESH</div><div class="skeleton-text"></div><div class="skeleton-text short"></div>`;
    return;
  }

  const allOnline = overview.devices.online === overview.devices.total;
  side.innerHTML = `
    <div class="side-top">
      <span class="side-label">MESH</span>
      <span class="pill ${allOnline ? 'ok' : 'warn'}"><i></i>${allOnline ? '运行中' : '部分离线'}</span>
    </div>
    <div class="side-online"><strong>${overview.devices.online}</strong><span>/ ${overview.devices.total} 台在线</span></div>
    <div class="side-stats">
      <div><span>平均延迟</span><b>${fmtMs(overview.avg_mesh_latency_ms)}</b></div>
      <div><span>公共中继</span><b>${fmtMs(overview.relay_latency_ms)}</b></div>
    </div>`;

  const sources = overview.sources;
  setSource('src-easytier', sources.easytier_ok);
  setSource('src-checks', sources.checks_ok);
  setSource(
    'src-agents',
    sources.agents_total === 0 ? null : sources.agents_ok === sources.agents_total,
  );

  const allOk =
    sources.easytier_ok &&
    sources.checks_ok &&
    (sources.agents_total === 0 || sources.agents_ok === sources.agents_total);
  const sync = $('#sync-status');
  if (sync) {
    sync.innerHTML = `<span class="dot ${allOk ? 'ok' : 'warn'}"></span><span>${allOk ? '数据同步正常' : '部分数据源异常'}</span>`;
    sync.title = allOk ? '数据同步正常' : '部分数据源异常';
  }
}

function updateBanner() {
  const banner = $('#banner');
  if (!banner) return;
  const notes = [];
  if (state.error) notes.push(`无法刷新数据：${state.error}`);
  const sources = state.overview && state.overview.sources;
  if (sources) {
    if (!sources.checks_ok && sources.checks_error) notes.push(`检查数据异常：${sources.checks_error}`);
    else if (!sources.checks_ok) notes.push('检查数据已过期');
    if (sources.agents_total > 0 && sources.agents_ok < sources.agents_total) {
      notes.push(`有 ${sources.agents_total - sources.agents_ok} 台主机的 Agent 不可用`);
    }
    if (!sources.easytier_ok) notes.push('EasyTier 链路数据已过期');
  }
  banner.innerHTML = notes.length
    ? `<div class="notice">${icon('alert', 15)}<span>${esc(notes.join('；'))}</span></div>`
    : '';
}

function updateChrome() {
  const view = state.route.view;
  const overview = state.overview;
  const detailDevice = state.detail && state.detail.device;
  const online = overview ? overview.devices.online : 0;
  const total = overview ? overview.devices.total : 0;

  const meta = {
    overview: {
      eyebrow: 'HOMELAB · MESH',
      title: '概览',
      subtitle: dateLine(),
    },
    devices: {
      eyebrow: 'FLEET · MESH',
      title: '设备',
      subtitle: `${online} / ${total} 台在线 · 点击设备查看详情`,
    },
    link: {
      eyebrow: 'EASYTIER · MESH',
      title: '链路',
      subtitle: '路径延迟 · 丢包 · 隧道路由',
    },
    checks: {
      eyebrow: 'HEALTH · MESH',
      title: '检查',
      subtitle: 'TCP / HTTP 检查 · 最近 24 小时可用率',
    },
    device: {
      eyebrow: 'DEVICE · MESH',
      title: '设备详情',
      subtitle: detailDevice
        ? `${detailDevice.role}${detailDevice.mesh_ip ? ` · ${detailDevice.mesh_ip}` : ''}`
        : '链路质量 · 主机指标 · 检查状态',
    },
  }[view] || {
    eyebrow: 'HOMELAB · MESH',
    title: '概览',
    subtitle: dateLine(),
  };

  const eyebrow = $('#page-eyebrow');
  if (eyebrow) eyebrow.textContent = meta.eyebrow;
  const title = $('#page-title');
  if (title) title.textContent = meta.title;
  const subtitle = $('#subtitle');
  if (subtitle) subtitle.textContent = meta.subtitle;
  document.title = `Lantel · ${meta.title}`;

  const live = $('#live-chip');
  if (live) {
    live.classList.toggle('warn', Boolean(state.error));
    const label = live.querySelector('span:last-child');
    if (label) label.textContent = state.error ? '连接中断' : '实时 · 10s';
  }

  const updated = $('#updated');
  if (updated) {
    updated.textContent = state.lastUpdated ? `最后更新 ${fmtRelative(state.lastUpdated)}` : '尚未同步';
  }

  updateSidebar();
  updateBanner();
}

/* ============================================================
   skeleton / errors
   ============================================================ */
function skeleton() {
  return `<section class="kpis">
      ${Array.from({ length: 4 }, () => '<div class="card skeleton kpi"></div>').join('')}
    </section>
    <div class="device-grid">
      ${Array.from({ length: 2 }, () => '<div class="card skeleton device"></div>').join('')}
    </div>`;
}

function errorState() {
  return `<div class="card empty-state">
    <h2>暂时无法连接 Lantel</h2>
    <p>${esc(state.error || '请求失败')}</p>
    <button class="btn" type="button" id="retry">重试</button>
  </div>`;
}

function bindRetry() {
  const button = $('#retry');
  if (button) button.addEventListener('click', () => refresh());
}

/* ============================================================
   data
   ============================================================ */
async function api(path) {
  const response = await fetch(path, { headers: { accept: 'application/json' } });
  if (!response.ok) {
    throw new Error(`${response.status} ${response.statusText}`);
  }
  return response.json();
}

async function refresh() {
  const hasCurrentData = state.route.view === 'device' ? Boolean(state.detail) : Boolean(state.overview);
  if (!hasCurrentData) state.loading = true;

  try {
    if (state.route.view === 'device') {
      const [overview, detail] = await Promise.all([
        api('/api/overview'),
        api(`/api/devices/${encodeURIComponent(state.detailId)}?range=${state.range}`),
      ]);
      state.overview = overview;
      state.detail = detail;
    } else {
      const [overview, devices, checks, traffic, latency] = await Promise.all([
        api('/api/overview'),
        api('/api/devices'),
        api('/api/checks'),
        api('/api/mesh/traffic'),
        api('/api/mesh/latency'),
      ]);
      state.overview = overview;
      state.devices = devices;
      state.checks = checks;
      state.meshTraffic = traffic;
      state.meshLatency = latency;
    }
    state.error = null;
    state.lastUpdated = Math.floor(Date.now() / 1000);
  } catch (error) {
    state.error = error && error.message ? error.message : '请求失败';
  }

  state.loading = false;
  render();
}

/* ============================================================
   render / router
   ============================================================ */
function render() {
  updateChrome();
  const view = $('#app-view');
  if (!view) return;

  const routeView = state.route.view;
  const hasData = routeView === 'device' ? Boolean(state.detail) : Boolean(state.overview);
  if (!hasData && state.error) {
    view.innerHTML = errorState();
    bindRetry();
    return;
  }

  switch (routeView) {
    case 'device':
      renderDetail(view);
      break;
    case 'devices':
      renderDevicesPage(view);
      break;
    case 'link':
      renderLinkPage(view);
      break;
    case 'checks':
      renderChecksPage(view);
      break;
    default:
      renderOverview(view);
  }
}

function setActiveNav(view) {
  const active = view === 'device' ? 'devices' : view;
  $$('.nav a').forEach((link) => {
    const isActive = link.dataset.view === active;
    link.classList.toggle('active', isActive);
    if (isActive) link.setAttribute('aria-current', 'page');
    else link.removeAttribute('aria-current');
  });
}

function navigate(hash) {
  if (location.hash === hash) {
    handleRoute();
  } else {
    location.hash = hash;
  }
}

function parseRoute() {
  const raw = (location.hash || '').replace(/^#\/?/, '');
  const cut = raw.indexOf('/');
  const head = cut === -1 ? raw : raw.slice(0, cut);
  const tail = cut === -1 ? '' : raw.slice(cut + 1);

  if (head === 'device' && tail) {
    let id = tail;
    try {
      id = decodeURIComponent(tail);
    } catch (error) {
      /* malformed escape — keep the raw id */
    }
    return { view: 'device', id };
  }
  if (['overview', 'devices', 'link', 'checks'].includes(head)) {
    return { view: head };
  }
  return { view: 'overview' };
}

function handleRoute() {
  closeThemeMenu();
  state.route = parseRoute();
  state.detailId = state.route.id || null;
  state.detail = null;
  setActiveNav(state.route.view);
  window.scrollTo({ top: 0 });
  refresh();
}

/* ============================================================
   events / init
   ============================================================ */
function bindEvents() {
  const refreshButton = $('#refresh');
  if (refreshButton) {
    refreshButton.addEventListener('click', () => {
      refreshButton.classList.add('spinning');
      refresh().finally(() => {
        setTimeout(() => refreshButton.classList.remove('spinning'), 350);
      });
    });
  }

  const collapseButton = $('#collapse-btn');
  if (collapseButton) {
    collapseButton.addEventListener('click', () => {
      const next = !document.body.classList.contains('sidebar-collapsed');
      applySidebarCollapsed(next);
      closeThemeMenu();
      setTimeout(render, 260);
    });
  }

  window.addEventListener('hashchange', handleRoute);

  document.addEventListener('click', (event) => {
    const themeToggle = event.target.closest('[data-theme-toggle]');
    if (themeToggle) {
      event.preventDefault();
      event.stopPropagation();
      toggleThemeMenu(themeToggle);
      return;
    }

    const themeItem = event.target.closest('[data-theme-id]');
    if (themeItem) {
      setTheme(themeItem.dataset.themeId);
      closeThemeMenu();
      return;
    }

    if (event.target.closest('#theme-menu-close')) {
      closeThemeMenu();
      return;
    }

    if (!event.target.closest('#theme-menu')) closeThemeMenu();

    const device = event.target.closest('[data-device]');
    if (device) {
      navigate(`#/device/${encodeURIComponent(device.dataset.device)}`);
      return;
    }

    const range = event.target.closest('[data-range]');
    if (range) {
      state.range = range.dataset.range;
      refresh();
      return;
    }

    const navLink = event.target.closest('.nav a');
    if (navLink && navLink.getAttribute('href') === location.hash) {
      event.preventDefault();
      handleRoute();
    }
  });

  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') {
      closeThemeMenu();
      return;
    }
    if (event.key !== 'Enter' && event.key !== ' ') return;
    const target = event.target.closest ? event.target.closest('[data-device]') : null;
    if (target && target.tagName !== 'BUTTON') {
      event.preventDefault();
      navigate(`#/device/${encodeURIComponent(target.dataset.device)}`);
    }
  });

  window.addEventListener('scroll', closeThemeMenu, { passive: true });

  window.addEventListener(
    'resize',
    debounce(() => {
      closeThemeMenu();
      render();
    }, 180),
  );

  setInterval(refresh, 10000);
  setInterval(() => {
    const updated = $('#updated');
    if (updated) {
      updated.textContent = state.lastUpdated
        ? `最后更新 ${fmtRelative(state.lastUpdated)}`
        : '尚未同步';
    }
  }, 15000);
}

function init() {
  let storedTheme = null;
  let storedSidebar = null;
  try {
    storedTheme = localStorage.getItem(THEME_KEY);
    storedSidebar = localStorage.getItem(SIDEBAR_KEY);
  } catch (error) {
    /* private mode / blocked storage */
  }

  const queryTheme = new URLSearchParams(location.search).get('theme');
  const initialTheme = THEMES.some((theme) => theme.id === queryTheme)
    ? queryTheme
    : THEMES.some((theme) => theme.id === storedTheme)
      ? storedTheme
      : DEFAULT_THEME;

  setTheme(initialTheme, {
    persist: !queryTheme && storedTheme !== initialTheme,
    rerender: false,
  });
  applySidebarCollapsed(storedSidebar === '1', { persist: false });

  bindEvents();
  handleRoute();
}

init();
