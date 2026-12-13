"use strict";

const get = (id) => document.getElementById(id);
const dynamicEnglish = {
  "Este navegador não oferece notificações.": "This browser does not support notifications.",
  "Alertas ativos": "Alerts enabled",
  "Os alertas são exibidos enquanto este painel estiver aberto.": "Alerts are shown while this dashboard is open.",
  "Notificações bloqueadas. Altere a permissão nas configurações do navegador.": "Notifications are blocked. Change the permission in your browser settings.",
  "Comunicação indisponível": "Communication unavailable",
  "O monitor perdeu a comunicação com o nobreak.": "The monitor lost communication with the UPS.",
  "Nobreak em bateria": "UPS on battery",
  "Energia retornou": "Power restored",
  "A alimentação passou para a bateria.": "The UPS switched to battery power.",
  "O nobreak voltou a operar pela rede.": "The UPS switched back to mains power.",
  "A comunicação voltou e o nobreak está operando em bateria.": "Communication resumed and the UPS is on battery power.",
  "Últimas 24 horas": "Last 24 hours",
  "Últimos 7 dias": "Last 7 days",
  "Últimos 30 dias": "Last 30 days",
  " interrupção": " outage",
  " interrupções": " outages",
  "Tempo observado: ": "Observed time: ",
  "Maior duração observada: ": "Longest observed duration: ",
  " com lacuna de comunicação, sem duração no total": " with a communication gap, excluded from duration totals",
  "Última leitura ": "Last reading ",
  "Indisponível nesta leitura": "Unavailable in this reading",
  "Operando em bateria": "On battery power",
  "Operando pela rede": "On mains power",
  "Nenhuma interrupção registrada.": "No outages recorded.",
  "Em andamento ou desconhecido": "Ongoing or unknown",
  "Houve lacuna de monitoramento": "Monitoring gap",
  "Aproximada": "Approximate",
  "O painel perdeu a conexão com o serviço local.": "The dashboard lost its connection to the local service.",
  "Aguardando leitura": "Waiting for a reading",
  "Coleta ativa": "Collecting data",
  "Coleta indisponível": "Collection unavailable"
};
let language = "pt-BR";
function tr(value) { return language === "en-US" ? (dynamicEnglish[value] || value) : value; }
let lastConnection = { status: "waiting", detail: "" };
let lastSummary = [];

const staticEnglish = {
  "Monitor do nobreak": "UPS Monitor",
  "Alertas no navegador": "Browser alerts",
  "Ativar alertas": "Enable alerts",
  "Ative as notificações para receber avisos neste navegador enquanto o painel estiver aberto.": "Enable notifications to receive alerts in this browser while the dashboard is open.",
  "Alimentação": "Power source",
  "Alimentação e bateria": "Power and battery",
  "Indicação de bateria": "Battery indicator",
  "Informada pelo nobreak": "Reported by the UPS",
  "Carga na saída": "Output load",
  "Energia e autonomia": "Energy and runtime",
  "Autonomia restante, energia em Wh, tempo para carregar e potências em watts estão indisponíveis com os dados confirmados deste equipamento.": "Remaining runtime, energy in Wh, charging time, and power in watts are unavailable from the confirmed data for this device.",
  "Últimas medições": "Latest readings",
  "Entrada": "Input",
  "Saída": "Output",
  "Frequência de saída": "Output frequency",
  "Temperatura": "Temperature",
  "Interrupções de energia": "Power interruptions",
  "Horários e duração aproximados, conforme as leituras. Lacunas de comunicação são indicadas na tabela.": "Times and durations are approximate, based on readings. Communication gaps are noted in the table.",
  "Início detectado": "Start detected",
  "Retorno detectado": "Return detected",
  "Duração": "Duration",
  "Confiabilidade": "Reliability",
  "Nenhuma interrupção registrada.": "No outages recorded.",
  "Histórico de bateria, carga e temperatura": "Battery, load, and temperature history",
  "Histórico da indicação de bateria em porcentagem": "Battery indicator history as a percentage",
  "Histórico da carga na saída em porcentagem": "Output load history as a percentage",
  "Histórico da temperatura em graus Celsius": "Temperature history in degrees Celsius",
  "Sem dados no intervalo exibido.": "No data in the displayed period.",
  "Tensão ao longo do tempo": "Voltage over time",
  "Gráfico das tensões de entrada e saída, em volts.": "Input and output voltage chart, in volts.",
  "Aguardando a primeira leitura do nobreak.": "Waiting for the first UPS reading.",
  "Medições recentes": "Recent readings",
  "Exportar histórico CSV": "Export CSV history",
  "Horário": "Time",
  "Frequência": "Frequency",
  "Nenhuma medição registrada.": "No readings recorded.",
  "Nenhuma leitura registrada": "No readings recorded",
  "Aguardando leitura": "Waiting for a reading",
  "Coleta ativa": "Collecting data",
  "Coleta indisponível": "Collection unavailable"
};
Object.assign(dynamicEnglish, staticEnglish);
const staticText = [];
const staticLabels = [];
function initializeLanguage() {
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (walker.nextNode()) {
    const node = walker.currentNode;
    const value = node.nodeValue.trim();
    if (staticEnglish[value]) staticText.push({ node, value });
  }
  document.querySelectorAll("[aria-label]").forEach((node) => {
    const value = node.getAttribute("aria-label");
    if (staticEnglish[value]) staticLabels.push({ node, value });
  });
  let stored;
  try { stored = localStorage.getItem("sms-ups-language"); } catch { /* storage may be unavailable */ }
  setLanguage(stored === "en-US" ? "en-US" : "pt-BR");
  document.querySelectorAll("[data-language]").forEach((button) => {
    button.addEventListener("click", () => setLanguage(button.dataset.language));
  });
}
function setLanguage(next) {
  language = next;
  try { localStorage.setItem("sms-ups-language", next); } catch { /* storage may be unavailable */ }
  document.documentElement.lang = next;
  document.title = tr("Monitor do nobreak");
  window.webkit?.messageHandlers?.language?.postMessage(next);
  for (const { node, value } of staticText) node.nodeValue = tr(value);
  for (const { node, value } of staticLabels) node.setAttribute("aria-label", tr(value));
  document.querySelectorAll("[data-language]").forEach((button) => button.setAttribute("aria-pressed", String(button.dataset.language === next)));
  numberFormat = new Intl.NumberFormat(next, { minimumFractionDigits: 1, maximumFractionDigits: 1 });
  dateFormat = new Intl.DateTimeFormat(next, { dateStyle: "short", timeStyle: "medium" });
  axisTime = new Intl.DateTimeFormat(next, { hour: "2-digit", minute: "2-digit", second: "2-digit" });
  updateNotificationStatus();
  showReadings();
  showOutages();
  showSummary(lastSummary);
  markConnection(lastConnection.status, lastConnection.detail);
}

const statusPill = get("status");
const detail = get("connection-detail");
const chart = get("chart");
const chartContext = chart.getContext("2d");
let numberFormat = new Intl.NumberFormat("pt-BR", { minimumFractionDigits: 1, maximumFractionDigits: 1 });
let dateFormat = new Intl.DateTimeFormat("pt-BR", { dateStyle: "short", timeStyle: "medium" });
let axisTime = new Intl.DateTimeFormat("pt-BR", { hour: "2-digit", minute: "2-digit", second: "2-digit" });
const labels = { waiting: "Aguardando leitura", live: "Coleta ativa", unavailable: "Coleta indisponível" };
const fields = [
  ["input-voltage", "input_voltage", "V"],
  ["output-voltage", "output_voltage", "V"],
  ["frequency", "output_frequency", "Hz"],
  ["temperature", "temperature", "°C"],
];
let history = [];
let outages = [];
let previousConnection = null;
let previousPower = null;
const notificationButton = get("enable-notifications");

function updateNotificationStatus() {
  notificationButton.textContent = tr("Ativar alertas");
  get("notification-status").textContent = tr("Ative as notificações para receber avisos neste navegador enquanto o painel estiver aberto.");
  if (!("Notification" in window)) {
    notificationButton.disabled = true;
    get("notification-status").textContent = tr("Este navegador não oferece notificações.");
  } else if (Notification.permission === "granted") {
    notificationButton.disabled = true;
    notificationButton.textContent = tr("Alertas ativos");
    get("notification-status").textContent = tr("Os alertas são exibidos enquanto este painel estiver aberto.");
  } else if (Notification.permission === "denied") {
    notificationButton.disabled = true;
    get("notification-status").textContent = tr("Notificações bloqueadas. Altere a permissão nas configurações do navegador.");
  }
}

notificationButton.addEventListener("click", async () => {
  await Notification.requestPermission();
  updateNotificationStatus();
});
function notify(title, body) {
  if ("Notification" in window && Notification.permission === "granted") {
    new Notification(title, { body });
  }
}

function checkAlerts(connection, latest) {
  if (previousConnection !== "unavailable" && connection === "unavailable") {
    notify(tr("Comunicação indisponível"), tr("O monitor perdeu a comunicação com o nobreak."));
  }
  if (connection === "live" && latest?.on_battery != null) {
    if (previousConnection === "live" && previousPower !== null && previousPower !== latest.on_battery) {
      notify(latest.on_battery ? tr("Nobreak em bateria") : tr("Energia retornou"),
        latest.on_battery ? tr("A alimentação passou para a bateria.") : tr("O nobreak voltou a operar pela rede."));
    } else if (previousConnection !== "live" && latest.on_battery) {
      notify(tr("Nobreak em bateria"), tr("A comunicação voltou e o nobreak está operando em bateria."));
    }
    previousPower = latest.on_battery;
  }
  previousConnection = connection;
}

function duration(ms) {
  const seconds = Math.floor(ms / 1000);
  return Math.floor(seconds / 3600) + "h " + Math.floor(seconds % 3600 / 60) + (language === "en-US" ? "m " : "min ") + seconds % 60 + "s";
}

function showSummary(summary) {
  const container = get("outage-summary");
  container.replaceChildren();
  for (const [index, name] of [tr("Últimas 24 horas"), tr("Últimos 7 dias"), tr("Últimos 30 dias")].entries()) {
    const item = summary[index];
    if (!item) continue;
    const card = document.createElement("article");
    const title = document.createElement("h3");
    title.textContent = name;
    card.append(title);
    for (const line of [
      item.count + (item.count === 1 ? tr(" interrupção") : tr(" interrupções")),
      tr("Tempo observado: ") + duration(item.total_ms),
      tr("Maior duração observada: ") + duration(item.longest_ms),
      ...(item.uncertain_count ? [item.uncertain_count + tr(" com lacuna de comunicação, sem duração no total")] : []),
    ]) {
      const paragraph = document.createElement("p");
      paragraph.textContent = line;
      card.append(paragraph);
    }
    container.append(card);
  }
}

function drawMetricChart(id, emptyId, key, unit, color) {
  const canvas = get(id);
  const values = history.filter((sample) => sample[key] != null && Number.isFinite(sample[key]));
  get(emptyId).hidden = values.length > 0;
  const { width, height } = canvas.getBoundingClientRect();
  if (width < 80 || height < 60) return;
  const ratio = window.devicePixelRatio || 1;
  canvas.width = Math.round(width * ratio);
  canvas.height = Math.round(height * ratio);
  if (!values.length) return;
  const ctx = canvas.getContext("2d");
  ctx.scale(ratio, ratio);
  const left = 42, right = width - 10, top = 16, bottom = height - 25;
  const nums = values.map((sample) => sample[key]);
  const low = unit === "%" ? Math.min(0, Math.floor(Math.min(...nums) / 10) * 10) : Math.floor((Math.min(...nums) - 2) / 5) * 5;
  const high = unit === "%" ? Math.max(100, Math.ceil(Math.max(...nums) / 10) * 10) : Math.ceil((Math.max(...nums) + 2) / 5) * 5;
  const first = history[0].recorded_at_ms, last = history.at(-1).recorded_at_ms;
  const x = (t) => first === last ? (left + right) / 2 : left + (right - left) * (t - first) / (last - first);
  const y = (v) => bottom - (bottom - top) * (v - low) / (high - low);
  ctx.font = "11px system-ui, sans-serif";
  ctx.fillStyle = "#52626f";
  ctx.strokeStyle = "#dce5e9";
  ctx.textAlign = "right";
  ctx.textBaseline = "middle";
  for (let i = 0; i <= 4; i++) {
    const value = low + (high - low) * i / 4;
    ctx.fillText(numberFormat.format(value) + unit, left - 5, y(value), left - 6);
    ctx.beginPath();
    ctx.moveTo(left, y(value));
    ctx.lineTo(right, y(value));
    ctx.stroke();
  }
  ctx.textBaseline = "top";
  ctx.textAlign = "left";
  ctx.fillText(axisTime.format(first), left, bottom + 7);
  if (last !== first) {
    ctx.textAlign = "right";
    ctx.fillText(axisTime.format(last), right, bottom + 7);
  }
  ctx.strokeStyle = color;
  ctx.fillStyle = color;
  ctx.lineWidth = 2;
  ctx.beginPath();
  let drawing = false;
  for (const sample of history) {
    if (sample[key] == null || !Number.isFinite(sample[key])) { drawing = false; continue; }
    if (drawing) ctx.lineTo(x(sample.recorded_at_ms), y(sample[key]));
    else ctx.moveTo(x(sample.recorded_at_ms), y(sample[key]));
    drawing = true;
  }
  ctx.stroke();
  const latest = values.at(-1);
  ctx.beginPath();
  ctx.arc(x(latest.recorded_at_ms), y(latest[key]), 3, 0, Math.PI * 2);
  ctx.fill();
}

function drawMetrics() {
  drawMetricChart("battery-chart", "battery-empty", "battery_indicator", "%", "#00786b");
  drawMetricChart("load-chart", "load-empty", "load_percent", "%", "#454caa");
  drawMetricChart("temperature-chart", "temperature-empty", "temperature", "°C", "#b65625");
}

function markConnection(status, message = "") {
  statusPill.dataset.status = status;
  statusPill.textContent = tr(labels[status]);
  detail.hidden = !message;
  detail.textContent = language === "en-US" && message && !dynamicEnglish[message] ? "Details (Portuguese): " + message : tr(message);
  document.querySelector(".metrics").classList.toggle("is-stale", status !== "live" && history.length > 0);
  document.querySelector(".power-status").classList.toggle("is-stale", status !== "live" && history.length > 0);
}

function showReadings() {
  const latest = history.at(-1);
  if (!latest) return;

  const time = get("last-reading");
  time.dateTime = new Date(latest.recorded_at_ms).toISOString();
  time.textContent = tr("Última leitura ") + dateFormat.format(latest.recorded_at_ms);
  get("power-source").textContent = latest.on_battery == null
    ? tr("Indisponível nesta leitura")
    : latest.on_battery ? tr("Operando em bateria") : tr("Operando pela rede");
  get("battery-indicator").textContent = latest.battery_indicator == null
    ? "—" : numberFormat.format(latest.battery_indicator);
  get("battery-unit").hidden = latest.battery_indicator == null;
  get("load-percent").textContent = latest.load_percent == null ? "—" : numberFormat.format(latest.load_percent);
  get("load-unit").hidden = latest.load_percent == null;
  for (const [id, key] of fields) get(id).textContent = numberFormat.format(latest[key]);

  const rows = document.createDocumentFragment();
  for (const sample of history.slice(-12).reverse()) {
    const row = document.createElement("tr");
    row.insertCell().textContent = dateFormat.format(sample.recorded_at_ms);
    for (const [, key, unit] of fields) {
      row.insertCell().textContent = numberFormat.format(sample[key]) + " " + unit;
    }
    rows.append(row);
  }
  get("rows").replaceChildren(rows);
  get("chart-empty").hidden = true;
  drawChart();
  drawMetrics();
}

function showOutages() {
  const rows = document.createDocumentFragment();
  if (!outages.length) {
    const row = document.createElement("tr");
    const cell = row.insertCell();
    cell.colSpan = 4;
    cell.textContent = tr("Nenhuma interrupção registrada.");
    rows.append(row);
  }
  for (const outage of outages) {
    const row = document.createElement("tr");
    row.insertCell().textContent = dateFormat.format(outage.started_at_ms);
    row.insertCell().textContent = outage.ended_at_ms == null ? tr("Em andamento ou desconhecido") : dateFormat.format(outage.ended_at_ms);
    const elapsed = outage.ended_at_ms == null ? null : Math.max(0, outage.ended_at_ms - outage.started_at_ms);
    row.insertCell().textContent = elapsed == null ? "—" : duration(elapsed);
    row.insertCell().textContent = outage.uncertain ? tr("Houve lacuna de monitoramento") : tr("Aproximada");
    rows.append(row);
  }
  get("outages").replaceChildren(rows);
}

function drawChart() {
  if (!chartContext || history.length === 0) return;
  const { width, height } = chart.getBoundingClientRect();
  if (width < 80 || height < 60) return;
  const ratio = window.devicePixelRatio || 1;
  chart.width = Math.round(width * ratio);
  chart.height = Math.round(height * ratio);
  const ctx = chartContext;
  ctx.scale(ratio, ratio);
  const left = 45, right = width - 8, top = 15, bottom = height - 27;
  const values = history.flatMap((sample) => [sample.input_voltage, sample.output_voltage]);
  const low = Math.floor((Math.min(...values) - 2) / 5) * 5;
  const high = Math.ceil((Math.max(...values) + 2) / 5) * 5;
  const first = history[0].recorded_at_ms;
  const last = history.at(-1).recorded_at_ms;
  const elapsed = last - first;
  const x = (stamp, index) => {
    if (elapsed > 0) return left + (right - left) * Math.min(1, Math.max(0, (stamp - first) / elapsed));
    if (history.length > 1) return left + (right - left) * index / (history.length - 1);
    return (left + right) / 2;
  };
  const y = (voltage) => bottom - (bottom - top) * (voltage - low) / (high - low);
  ctx.font = "12px system-ui, sans-serif";
  ctx.fillStyle = "#52626f";
  ctx.strokeStyle = "#dce5e9";
  ctx.textAlign = "right";
  ctx.textBaseline = "middle";
  const tickStep = Math.max(5, Math.ceil((high - low) / 20) * 5);
  for (let voltage = low; voltage <= high; voltage += tickStep) {
    const row = y(voltage);
    ctx.fillText(numberFormat.format(voltage) + " V", left - 6, row, left - 8);
    ctx.beginPath();
    ctx.moveTo(left, row);
    ctx.lineTo(right, row);
    ctx.stroke();
  }
  ctx.textBaseline = "top";
  ctx.textAlign = "left";
  ctx.fillText(axisTime.format(first), left, bottom + 8);
  if (last !== first) {
    ctx.textAlign = "right";
    ctx.fillText(axisTime.format(last), right, bottom + 8);
  }
  for (const [key, color] of [["input_voltage", "#00786b"], ["output_voltage", "#454caa"]]) {
    ctx.strokeStyle = color;
    ctx.fillStyle = color;
    ctx.lineWidth = 2.3;
    ctx.beginPath();
    history.forEach((sample, i) => {
      const px = x(sample.recorded_at_ms, i), py = y(sample[key]);
      if (i === 0) ctx.moveTo(px, py);
      else ctx.lineTo(px, py);
    });
    ctx.stroke();
    ctx.beginPath();
    ctx.arc(x(last, history.length - 1), y(history.at(-1)[key]), 3.5, 0, 2 * Math.PI);
    ctx.fill();
  }
}

async function refresh() {
  try {
    const response = await fetch("/api/measurements", { cache: "no-store" });
    if (!response.ok) throw new Error(String(response.status));
    const data = await response.json();
    const { connection, measurements } = data;
    lastConnection = connection;
    lastSummary = data.summary;
    history = measurements;
    outages = data.outages;
    checkAlerts(connection.status, history.at(-1));
    showReadings();
    showOutages();
    showSummary(data.summary);
    markConnection(connection.status, connection.detail);
  } catch {
    checkAlerts("unavailable", null);
    lastConnection = { status: "unavailable", detail: "O painel perdeu a conexão com o serviço local." };
    markConnection(lastConnection.status, lastConnection.detail);
  } finally {
    window.setTimeout(refresh, 2000);
  }
}

new ResizeObserver(drawChart).observe(chart);
for (const id of ["battery-chart", "load-chart", "temperature-chart"]) {
  new ResizeObserver(drawMetrics).observe(get(id));
}
initializeLanguage();
refresh();
