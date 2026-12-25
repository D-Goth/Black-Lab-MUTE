'use strict';

// [UI-01]
const invoke = (command, args) => window.__TAURI__.core.invoke(command, args);

const els = {
  profile: document.getElementById('profile'),
  optsToggle: document.getElementById('opts-toggle'),
  options: document.getElementById('options'),
  optGlass: document.getElementById('opt-glass'),
  optSkipped: document.getElementById('opt-skipped'),
  banner: document.getElementById('banner'),
  list: document.getElementById('list'),
  summary: document.getElementById('summary'),
  preview: document.getElementById('preview'),
  apply: document.getElementById('apply'),
  revert: document.getElementById('revert'),
  log: document.getElementById('log'),
  confirm: document.getElementById('confirm'),
  confirmText: document.getElementById('confirm-text'),
  confirmNotes: document.getElementById('confirm-notes'),
  confirmOk: document.getElementById('confirm-ok'),
  confirmCancel: document.getElementById('confirm-cancel'),
};

const view = {
  data: null,
  selected: new Set(),
  busy: false,
};

const LABELS = {
  state: { applied: 'Appliqué', partial: 'Partiel', notapplied: 'À appliquer', oneshot: 'Action ponctuelle' },
  risk: { low: 'Risque faible', medium: 'Risque moyen', high: 'Risque élevé' },
  reversibility: { full: 'Réversible', partial: 'Partiellement réversible', none: 'Irréversible', neutral: 'Rien à annuler' },
  outcome: { done: 'terminé', nothing: 'rien à faire', partial: 'partiel', failed: 'échec' },
  preview: { done: 'modifications prévues', nothing: 'rien à faire', partial: 'partiel', failed: 'échec' },
};

// [UI-02]
const prefs = {
  get(name, fallback) {
    try {
      const value = window.localStorage.getItem(`cleanup.${name}`);
      return value === null ? fallback : value;
    } catch (_) {
      return fallback;
    }
  },
  set(name, value) {
    try {
      window.localStorage.setItem(`cleanup.${name}`, String(value));
    } catch (_) {
      return;
    }
  },
};

function element(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

// [UI-03]
function buildRow(tweak) {
  const row = element('label', `row ${tweak.state}`);
  const box = document.createElement('input');
  box.type = 'checkbox';
  box.checked = view.selected.has(tweak.id);
  box.addEventListener('change', () => {
    if (box.checked) view.selected.add(tweak.id);
    else view.selected.delete(tweak.id);
    renderSummary();
  });
  const body = element('div', 'row-body');
  const head = element('div', 'row-head');
  head.append(
    element('span', 'row-title', tweak.title),
    element('span', `chip ${tweak.state}`, LABELS.state[tweak.state]),
    element('span', `chip risk-${tweak.risk}`, LABELS.risk[tweak.risk]),
  );
  const meta = [LABELS.reversibility[tweak.reversibility]];
  if (tweak.restart) meta.push('Redémarrage nécessaire');
  body.append(head, element('p', 'row-desc', tweak.description), element('p', 'row-meta', meta.join(' · ')));
  row.append(box, body);
  return row;
}

function renderList() {
  const groups = new Map();
  for (const tweak of view.data.tweaks) {
    if (!groups.has(tweak.category)) groups.set(tweak.category, []);
    groups.get(tweak.category).push(tweak);
  }
  const fragment = document.createDocumentFragment();
  for (const [category, tweaks] of groups) {
    const group = element('section', 'group glass');
    group.append(element('h2', '', category));
    for (const tweak of tweaks) group.append(buildRow(tweak));
    fragment.append(group);
  }
  els.list.replaceChildren(fragment);
}

// [UI-04]
function selectedTweaks() {
  return view.data.tweaks.filter((t) => view.selected.has(t.id));
}

function renderSummary() {
  const chosen = selectedTweaks();
  const irreversible = chosen.filter((t) => t.reversibility === 'partial' || t.reversibility === 'none').length;
  const high = chosen.filter((t) => t.risk === 'high').length;
  const lines = [`${chosen.length} réglage(s) sélectionné(s).`];
  if (irreversible > 0) lines.push(`${irreversible} ne sont pas entièrement réversibles.`);
  if (high > 0) lines.push(`${high} à risque élevé.`);
  els.summary.textContent = lines.join(' ');
  els.preview.disabled = view.busy || chosen.length === 0;
  els.apply.disabled = view.busy || chosen.length === 0;
  els.revert.disabled = view.busy || view.data.info.journalLen === 0;
}

function applyProfile() {
  const profile = els.profile.value;
  const wanted = new Set(view.data.defaults[profile]);
  view.selected = new Set(view.data.tweaks.filter((t) => wanted.has(t.id) && t.state !== 'applied').map((t) => t.id));
  prefs.set('profile', profile);
  renderList();
  renderSummary();
}

// [UI-05]
function renderBanner() {
  const { info } = view.data;
  const notes = [];
  if (info.backend === 'simulation') {
    notes.push('Mode simulation : aucun réglage de ce système n’est modifié. L’accès réel à Windows arrive au prochain jalon.');
  }
  if (!info.context.admin) notes.push('Les droits administrateur sont nécessaires pour appliquer ces réglages.');
  if (info.context.domainJoined) {
    notes.push('Ce poste est joint à un domaine : les stratégies de groupe peuvent annuler ces réglages. Voyez avec votre service informatique.');
  }
  els.banner.replaceChildren(...notes.map((text) => element('p', '', text)));
  els.banner.hidden = notes.length === 0;
}

// [UI-06]
function renderReport(report) {
  const showSkipped = els.optSkipped.checked;
  const fragment = document.createDocumentFragment();
  const prefix = report.mode === 'preview' ? 'Aperçu' : 'Résultat';
  for (const item of report.items) {
    fragment.append(element('p', 'log-item', `${prefix} — ${item.title} : ${(report.mode === 'preview' ? LABELS.preview : LABELS.outcome)[item.outcome]}`));
    for (const line of item.lines) {
      if (line.level === 'skip' && !showSkipped) continue;
      fragment.append(element('p', `log-line ${line.level}`, line.text));
    }
  }
  if (report.freedBytes > 0) {
    fragment.append(element('p', 'log-item', `Espace libéré : ${formatBytes(report.freedBytes)}`));
  }
  if (report.restartNeeded) {
    fragment.append(element('p', 'log-item', 'Un redémarrage est nécessaire pour terminer.'));
  }
  els.log.replaceChildren(fragment);
  els.log.scrollTop = 0;
}

function formatBytes(bytes) {
  const units = ['o', 'Ko', 'Mo', 'Go'];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return unit === 0 ? `${bytes} o` : `${value.toFixed(1).replace('.', ',')} ${units[unit]}`;
}

function showError(error) {
  els.log.replaceChildren(element('p', 'log-line error', String(error)));
}

// [UI-07]
async function execute(command, args) {
  view.busy = true;
  renderSummary();
  try {
    const result = await invoke(command, args);
    view.data = result.state;
    view.selected = new Set([...view.selected].filter((id) => view.data.tweaks.some((t) => t.id === id && t.state !== 'applied')));
    renderBanner();
    renderList();
    renderReport(result.report);
  } catch (error) {
    showError(error);
  } finally {
    view.busy = false;
    renderSummary();
  }
}

function ids() {
  return selectedTweaks().map((t) => t.id);
}

function openConfirm() {
  const chosen = selectedTweaks();
  const notes = [];
  const irreversible = chosen.filter((t) => t.reversibility === 'partial' || t.reversibility === 'none');
  if (irreversible.length > 0) {
    notes.push(`Non entièrement réversible : ${irreversible.map((t) => t.title).join(', ')}.`);
  }
  if (chosen.some((t) => t.risk === 'high')) {
    notes.push('Au moins un réglage est à risque élevé.');
  }
  if (!chosen.some((t) => t.id === 'restore-point')) {
    notes.push('Aucun point de restauration n’est sélectionné.');
  }
  if (chosen.some((t) => t.restart)) {
    notes.push('Un redémarrage sera nécessaire.');
  }
  els.confirmText.textContent = `${chosen.length} réglage(s) vont être appliqués à ce poste.`;
  els.confirmNotes.replaceChildren(...notes.map((text) => element('li', '', text)));
  els.confirm.showModal();
}

// [UI-08]
function setGlass(enabled) {
  document.body.classList.toggle('no-glass', !enabled);
  prefs.set('glass', enabled);
}

function bindControls() {
  els.profile.addEventListener('change', applyProfile);
  els.optsToggle.addEventListener('click', () => {
    const open = els.options.hidden;
    els.options.hidden = !open;
    els.optsToggle.setAttribute('aria-expanded', String(open));
  });
  els.optGlass.addEventListener('change', () => setGlass(els.optGlass.checked));
  els.preview.addEventListener('click', () => execute('run_tweaks', { ids: ids(), mode: 'preview' }));
  els.apply.addEventListener('click', openConfirm);
  els.revert.addEventListener('click', () => execute('revert_changes'));
  els.confirmCancel.addEventListener('click', () => els.confirm.close());
  els.confirmOk.addEventListener('click', () => {
    els.confirm.close();
    execute('run_tweaks', { ids: ids(), mode: 'apply' });
  });
}

// [UI-09]
async function start() {
  els.optGlass.checked = prefs.get('glass', 'true') === 'true';
  setGlass(els.optGlass.checked);
  els.profile.value = prefs.get('profile', 'personal');
  bindControls();
  try {
    view.data = await invoke('get_state');
  } catch (error) {
    showError(error);
    return;
  }
  renderBanner();
  applyProfile();
  els.log.replaceChildren(element('p', 'log-empty', 'Sélectionnez des réglages, puis prévisualisez avant d’appliquer.'));
}

if (window.__TAURI__) {
  start();
} else {
  els.log.replaceChildren(element('p', 'log-line error', 'Ouvrez Black-Lab Windows CleanUp depuis l’application.'));
}
