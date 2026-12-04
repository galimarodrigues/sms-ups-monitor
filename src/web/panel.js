"use strict";

const get = (id) => document.getElementById(id);
const statusPill = get("status");
const detail = get("connection-detail");
const chart = get("chart");
const chartContext = chart.getContext("2d");
const numberFormat = new Intl.NumberFormat("pt-BR", { minimumFractionDigits: 1, maximumFractionDigits: 1 });
const dateFormat = new Intl.DateTimeFormat("pt-BR", { dateStyle: "short", timeStyle: "medium" });
const axisTime = new Intl.DateTimeFormat("pt-BR", { hour: "2-digit", minute: "2-digit", second: "2-digit" });
const labels = {
  waiting: "Aguardando leitura",
  live: "Coleta ativa",
  unavailable: "Coleta indisponível",
};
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
  if (!("Notification" in window)) {
    notificationButton.disabled = true;
    get("notification-status").textContent = "Este navegador não oferece notificações.";
  } else if (Notification.permission === "granted") {
    notificationButton.disabled = true;
    notificationButton.textContent = "Alertas ativos";
    get("notification-status").textContent = "Os alertas são exibidos enquanto este painel estiver aberto.";
  } else if (Notification.permission === "denied") {
    notificationButton.disabled = true;
    get("notification-status").textContent = "Notificações bloqueadas. Altere a permissão nas configurações do navegador.";
  }
}

notificationButton.addEventListener("click", async () => {
  await Notification.requestPermission();
  updateNotificationStatus();
});
updateNotificationStatus();

function notify(title, body) {
  if ("Notification" in window && Notification.permission === "granted") {
    new Notification(title, { body });
  }
}

function checkAlerts(connection, latest) {
  if (previousConnection !== "unavailable" && connection === "unavailable") {
    notify("Comunicação indisponível", "O monitor perdeu a comunicação com o nobreak.");
  }
  if (connection === "live" && latest?.on_battery != null) {
    if (previousConnection === "live" && previousPower !== null && previousPower !== latest.on_battery) {
      notify(latest.on_battery ? "Nobreak em bateria" : "Energia retornou",
        latest.on_battery ? "A alimentação passou para a bateria." : "O nobreak voltou a operar pela rede.");
    } else if (previousConnection !== "live" && latest.on_battery) {
      notify("Nobreak em bateria", "A comunicação voltou e o nobreak está operando em bateria.");
    }
    previousPower = latest.on_battery;
  }
  previousConnection = connection;
}

function duration(ms) {
  const seconds = Math.floor(ms / 1000);
  return Math.floor(seconds / 3600) + "h " + Math.floor(seconds % 3600 / 60) + "min " + seconds % 60 + "s";
}

function showSummary(summary) {
  const container = get("outage-summary");
  container.replaceChildren();
  for (const [index, name] of ["Últimas 24 horas", "Últimos 7 dias", "Últimos 30 dias"].entries()) {
    const item = summary[index];
    if (!item) continue;
    const card = document.createElement("article");
    const title = document.createElement("h3");
    title.textContent = name;
    card.append(title);
    for (const line of [
      item.count + (item.count === 1 ? " interrupção" : " interrupções"),
      "Tempo observado: " + duration(item.total_ms),
      "Maior duração observada: " + duration(item.longest_ms),
      ...(item.uncertain_count ? [item.uncertain_count + " com lacuna de comunicação, sem duração no total"] : []),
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
  if (statusPill.dataset.status !== status) {
    statusPill.dataset.status = status;
    statusPill.textContent = labels[status];
  }
  detail.hidden = !message;
  detail.textContent = message;
  document.querySelector(".metrics").classList.toggle("is-stale", status !== "live" && history.length > 0);
  document.querySelector(".power-status").classList.toggle("is-stale", status !== "live" && history.length > 0);
}

function showReadings() {
  const latest = history.at(-1);
  if (!latest) return;

  const time = get("last-reading");
  time.dateTime = new Date(latest.recorded_at_ms).toISOString();
  time.textContent = "Última leitura " + dateFormat.format(latest.recorded_at_ms);
  get("power-source").textContent = latest.on_battery == null
    ? "Indisponível nesta leitura"
    : latest.on_battery ? "Operando em bateria" : "Operando pela rede";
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
    cell.textContent = "Nenhuma interrupção registrada.";
    rows.append(row);
  }
  for (const outage of outages) {
    const row = document.createElement("tr");
    row.insertCell().textContent = dateFormat.format(outage.started_at_ms);
    row.insertCell().textContent = outage.ended_at_ms == null ? "Em andamento ou desconhecido" : dateFormat.format(outage.ended_at_ms);
    const seconds = outage.ended_at_ms == null ? null : Math.max(0, Math.round((outage.ended_at_ms - outage.started_at_ms) / 1000));
    row.insertCell().textContent = seconds == null ? "—" : Math.floor(seconds / 3600) + "h " + Math.floor(seconds % 3600 / 60) + "min " + seconds % 60 + "s";
    row.insertCell().textContent = outage.uncertain ? "Houve lacuna de monitoramento" : "Aproximada";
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
    history = measurements;
    outages = data.outages;
    checkAlerts(connection.status, history.at(-1));
    showReadings();
    showOutages();
    showSummary(data.summary);
    markConnection(connection.status, connection.detail);
  } catch {
    checkAlerts("unavailable", null);
    markConnection("unavailable", "O painel perdeu a conexão com o serviço local.");
  } finally {
    window.setTimeout(refresh, 2000);
  }
}

new ResizeObserver(drawChart).observe(chart);
for (const id of ["battery-chart", "load-chart", "temperature-chart"]) {
  new ResizeObserver(drawMetrics).observe(get(id));
}
refresh();
