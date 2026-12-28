var scripts = [];
var selectedScript = null;
var currentFilter = 'all';
var currentSearch = '';

async function loadScripts() {
  try {
    scripts = await window.__TAURI__.core.invoke('get_scripts');
    renderScriptList();
    document.getElementById('script-count').textContent = scripts.length + ' scripts';
    document.getElementById('db-status').textContent = 'Loaded';
    document.getElementById('status-left').textContent = scripts.length + ' scripts loaded';
  } catch (e) {
    document.getElementById('status-left').textContent = 'Load failed: ' + e;
  }
}

function renderScriptList() {
  var container = document.getElementById('script-entries');
  var searchLower = currentSearch.toLowerCase();

  var filtered = scripts.filter(function(s) {
    if (currentFilter === 'studies' && s.type !== 'I') return false;
    if (currentFilter === 'strategies' && s.type !== 'S') return false;
    if (currentFilter === 'columns' && s.type !== 'Q') return false;
    if (currentFilter === 'scans' && s.type !== 'SC') return false;
    if (currentSearch && s.name.toLowerCase().indexOf(searchLower) === -1) return false;
    return true;
  });

  container.innerHTML = '';
  filtered.forEach(function(s) {
    var div = document.createElement('div');
    div.className = 'script-entry' + (selectedScript === s ? ' selected' : '');

    var nameDiv = document.createElement('div');
    nameDiv.className = 'entry-name';
    nameDiv.textContent = s.name;

    var metaDiv = document.createElement('div');
    metaDiv.className = 'meta';
    var typeBadge = s.type === 'S' ? 'strategy' : s.type === 'Q' ? 'column' : s.type === 'SC' ? 'scan' : 'study';
    var typeLabel = s.type === 'S' ? 'Strategy' : s.type === 'Q' ? 'Column' : s.type === 'SC' ? 'Scan' : 'Study';
    var badge = document.createElement('span');
    badge.className = 'badge ' + typeBadge;
    badge.textContent = typeLabel;
    var detail = document.createElement('span');
    detail.className = 'detail-text';
    detail.textContent = s.chars.toLocaleString() + ' chars';
    metaDiv.appendChild(badge);
    metaDiv.appendChild(detail);

    div.appendChild(nameDiv);
    div.appendChild(metaDiv);
    div.addEventListener('click', function() { selectScript(s); });
    container.appendChild(div);
  });
}

function selectScript(s) {
  selectedScript = s;
  document.getElementById('editor-container').innerHTML =
    '<pre style="margin:0;padding:16px;color:#c9d1d9;font-family:Cascadia Code,Fira Code,Consolas,monospace;font-size:13px;line-height:1.6;overflow:auto;height:100%;white-space:pre-wrap;word-wrap:break-word;tab-size:4;">' +
    escapeHtml(s.source) + '</pre>';
  renderScriptList();
  renderDetails(s);
}

function renderDetails(s) {
  var panel = document.getElementById('detail-content');
  var hashShort = s.hash ? s.hash.substring(0, 16) + '...' : 'N/A';
  panel.innerHTML = '';
  var fields = [
    ['Name', s.name],
    ['Type', s.type === 'S' ? 'Strategy' : s.type === 'Q' ? 'Custom Column' : s.type === 'SC' ? 'Stock Hacker Scan' : 'Study'],
    ['UUID', s.uuid || 'N/A'],
    ['Version', 'v' + (s.version_num || 1)],
    ['Origin', s.origin || 'N/A'],
    ['Characters', s.chars.toLocaleString()],
    ['SHA-256', hashShort],
  ];
  fields.forEach(function(f) {
    var label = document.createElement('div');
    label.className = 'label';
    label.textContent = f[0];
    var value = document.createElement('div');
    value.className = 'value' + (f[0] === 'UUID' || f[0] === 'SHA-256' ? ' mono' : '');
    value.textContent = f[1];
    panel.appendChild(label);
    panel.appendChild(value);
  });
}

function showMessage(msg) {
  document.getElementById('status-left').textContent = msg;
  // Also show in editor area for visibility
  var container = document.getElementById('editor-container');
  container.innerHTML = '<div style="padding:30px;color:#ffffff;font-size:16px;line-height:1.8;">' +
    '<div style="color:#58a6ff;font-size:20px;font-weight:bold;margin-bottom:16px;">Message</div>' +
    '<div>' + escapeHtml(msg) + '</div></div>';
}

function escapeHtml(str) {
  var div = document.createElement('div');
  div.textContent = str;
  return div.innerHTML;
}

// Wait for Tauri then initialize
function init() {
  if (!window.__TAURI__) {
    setTimeout(init, 50);
    return;
  }

  loadScripts();

  // User Guide
  document.getElementById('btn-help').addEventListener('click', function() {
    var container = document.getElementById('editor-container');
    container.innerHTML = '<div style="padding:30px;color:#ffffff;font-size:15px;line-height:2;overflow:auto;height:100%;">' +
      '<h1 style="color:#58a6ff;font-size:24px;margin-bottom:20px;">STP ThinkScript Manager — User Guide</h1>' +
      '<h2 style="color:#58a6ff;font-size:18px;margin:20px 0 10px;">What Is This Program?</h2>' +
      '<p>A free tool that finds, displays, and exports all your ThinkScript code from thinkorswim.</p>' +
      '<h2 style="color:#58a6ff;font-size:18px;margin:20px 0 10px;">Buttons</h2>' +
      '<p><b style="color:#3fb950;">Scan TOS</b> — Refreshes your script list from the thinkorswim cache</p>' +
      '<p><b>Export</b> — Select a script, click Export, pick a folder. Saves a .ts file.</p>' +
      '<p><b>Export All ZIP</b> — Saves ALL scripts as one ZIP file organized by type.</p>' +
      '<h2 style="color:#58a6ff;font-size:18px;margin:20px 0 10px;">Filter Tabs</h2>' +
      '<p><b>All</b> — Every script &nbsp; <b style="color:#3fb950;">Studies</b> — Chart indicators &nbsp; <b style="color:#58a6ff;">Strategies</b> — Buy/sell rules &nbsp; <b style="color:#d29922;">Columns</b> — Watchlist columns &nbsp; <b style="color:#f85149;">Scans</b> — Stock Hacker filters</p>' +
      '<h2 style="color:#58a6ff;font-size:18px;margin:20px 0 10px;">Code Viewer Tabs</h2>' +
      '<p><b>Source</b> — View the ThinkScript code</p>' +
      '<p><b>Versions</b> — Script metadata and version info</p>' +
      '<p><b>Dependencies</b> — What references and functions the script uses</p>' +
      '<h2 style="color:#58a6ff;font-size:18px;margin:20px 0 10px;">Important</h2>' +
      '<p>This program <b>only reads</b> your scripts. It never changes anything in thinkorswim.</p>' +
      '<p>Nothing is sent to the internet. No account needed. Completely free.</p>' +
      '<p>To import a script into TOS: export the .ts file, then use TOS thinkScript IDE → Import.</p>' +
      '<h2 style="color:#58a6ff;font-size:18px;margin:20px 0 10px;">Script Types Found</h2>' +
      '<p>Studies + Strategies: from main TOS cache file</p>' +
      '<p>Custom Columns: from custom_quotes_cache file</p>' +
      '<p>Stock Hacker Scans: from workspace files (only custom ThinkScript filters, not built-in presets)</p>' +
      '</div>';
  });

  // Filter tabs
  document.querySelectorAll('.script-list .tab').forEach(function(tab) {
    tab.addEventListener('click', function() {
      document.querySelectorAll('.script-list .tab').forEach(function(t) { t.classList.remove('active'); });
      tab.classList.add('active');
      var text = tab.textContent.toLowerCase().trim();
      currentFilter = text === 'studies' ? 'studies' : text === 'strategies' ? 'strategies' : text === 'columns' ? 'columns' : text === 'scans' ? 'scans' : 'all';
      renderScriptList();
    });
  });

  // Search
  document.getElementById('search-input').addEventListener('input', function(e) {
    currentSearch = e.target.value;
    renderScriptList();
  });

  // Scan TOS
  document.getElementById('btn-scan').addEventListener('click', async function() {
    this.textContent = 'Scanning...';
    this.disabled = true;
    try {
      scripts = await window.__TAURI__.core.invoke('get_scripts');
      renderScriptList();
      document.getElementById('script-count').textContent = scripts.length + ' scripts';
      document.getElementById('status-left').textContent = scripts.length + ' scripts refreshed from TOS cache';
    } catch (e) {
      document.getElementById('status-left').textContent = 'Scan failed: ' + e;
    }
    this.textContent = 'Scan TOS';
    this.disabled = false;
  });

  // Export single script — folder picker
  document.getElementById('btn-export').addEventListener('click', async function() {
    if (!selectedScript) {
      showMessage('Select a script from the list first, then click Export');
      return;
    }
    try {
      var folder = await window.__TAURI__.core.invoke('plugin:dialog|open', {
        options: { directory: true, title: 'Select export folder' }
      });
      if (!folder) return; // cancelled
      var result = await window.__TAURI__.core.invoke('export_script', {
        name: selectedScript.name,
        scriptType: selectedScript.type,
        source: selectedScript.source,
        exportPath: folder
      });
      showMessage('SUCCESS: ' + result);
    } catch (e) {
      showMessage('Export error: ' + e);
    }
  });

  // Export All as ZIP — save file picker
  document.getElementById('btn-export-all').addEventListener('click', async function() {
    try {
      var filepath = await window.__TAURI__.core.invoke('plugin:dialog|save', {
        options: {
          title: 'Save All Scripts as ZIP',
          defaultPath: 'STP-ThinkScripts-Export.zip',
          filters: [{ name: 'ZIP Archive', extensions: ['zip'] }]
        }
      });
      if (!filepath) return; // cancelled
      this.textContent = 'Exporting...';
      this.disabled = true;
      var result = await window.__TAURI__.core.invoke('export_all_zip', {
        exportPath: filepath
      });
      showMessage('SUCCESS: ' + result);
      this.textContent = 'Export All ZIP';
      this.disabled = false;
    } catch (e) {
      showMessage('ZIP export error: ' + e);
      this.textContent = 'Export All ZIP';
      this.disabled = false;
    }
  });


  // Editor tabs
  document.querySelectorAll('.editor-tabs .tab').forEach(function(tab, i) {
    tab.addEventListener('click', function() {
      document.querySelectorAll('.editor-tabs .tab').forEach(function(t) { t.classList.remove('active'); });
      tab.classList.add('active');
      if (!selectedScript) return;
      var container = document.getElementById('editor-container');
      var tabName = ['source', 'versions', 'dependencies'][i];

      if (tabName === 'source') {
        container.innerHTML = '<pre style="margin:0;padding:16px;color:#c9d1d9;font-family:Cascadia Code,Fira Code,Consolas,monospace;font-size:13px;line-height:1.6;overflow:auto;height:100%;white-space:pre-wrap;word-wrap:break-word;">' + escapeHtml(selectedScript.source) + '</pre>';
      } else if (tabName === 'versions') {
        container.innerHTML = '<pre style="margin:0;padding:16px;color:#c9d1d9;font-family:Cascadia Code,Fira Code,Consolas,monospace;font-size:13px;line-height:1.8;overflow:auto;height:100%;">' +
          '# Version History: ' + escapeHtml(selectedScript.name) + '\n' +
          '# Type: ' + (selectedScript.type === 'S' ? 'Strategy' : selectedScript.type === 'Q' ? 'Column' : selectedScript.type === 'SC' ? 'Scan' : 'Study') + '\n' +
          '# UUID: ' + escapeHtml(selectedScript.uuid) + '\n' +
          '# Characters: ' + selectedScript.chars + '\n' +
          '# SHA-256: ' + escapeHtml(selectedScript.hash) + '\n\n' +
          '# Current: v1 (from TOS cache scan)\n' +
          '# Full version tracking available in Phase 2 (database)' + '</pre>';
      } else if (tabName === 'dependencies') {
        var deps = analyzeDeps(selectedScript.source);
        container.innerHTML = '<pre style="margin:0;padding:16px;color:#c9d1d9;font-family:Cascadia Code,Fira Code,Consolas,monospace;font-size:13px;line-height:1.8;overflow:auto;height:100%;">' + deps + '</pre>';
      }
    });
  });
}

// Close init() is above. analyzeDeps is a standalone function.
function analyzeDeps(source) {
  var lines = source.split('\n');
  var refs = [];
  var scriptBlocks = [];
  var builtins = ['Average','RSI','MACD','BollingerBands','ExpAverage','SimpleMovingAvg',
    'Highest','Lowest','Sum','AbsValue','Max','Min','Round','Floor','Ceil'];

  lines.forEach(function(line, i) {
    var trimmed = line.trim();
    var refMatch = trimmed.match(/^reference\s+(\w+)/);
    if (refMatch) {
      var name = refMatch[1];
      var type = builtins.indexOf(name) >= 0 ? 'builtin' : 'custom';
      refs.push({ name: name, line: i + 1, type: type });
    }
    var scriptMatch = trimmed.match(/^script\s+(\w+)\s*\{/);
    if (scriptMatch) {
      scriptBlocks.push({ name: scriptMatch[1], line: i + 1 });
    }
  });

  var out = '# Dependency Analysis: ' + refs.length + ' reference(s), ' + scriptBlocks.length + ' script block(s)\n\n';
  if (refs.length > 0) {
    out += '# References:\n';
    refs.forEach(function(r) { out += '#   Line ' + r.line + ': ' + r.name + ' [' + r.type + ']\n'; });
    out += '\n';
  }
  if (scriptBlocks.length > 0) {
    out += '# Local script blocks:\n';
    scriptBlocks.forEach(function(s) { out += '#   Line ' + s.line + ': ' + s.name + ' [local_def]\n'; });
    out += '\n';
  }
  if (refs.length === 0 && scriptBlocks.length === 0) {
    out += '# No explicit references or script blocks detected.\n';
  }
  return out;
}

window.addEventListener('DOMContentLoaded', init);
