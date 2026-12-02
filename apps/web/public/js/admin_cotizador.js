// RENIU — Controlador interactivo para Cotizador Técnico-Comercial, Inventario, CRE y BCB
(function () {
  var state = {
    usdBob: 6.96,
    inventory: [],
    creProfiles: [],
    currentCre: null,
    lastResult: null,
    history: [],
    access: { is_admin: true, can_view_internal: true, can_edit_inventory: true, can_edit_cre: true }
  };

  function applyAccessRestrictions(ctx) {
    if (!ctx) return;
    state.access = ctx;
    if (!ctx.is_admin) {
      var adminLink = el('navAdminLink');
      if (adminLink) adminLink.style.display = 'none';
    }
    if (!ctx.can_edit_inventory) {
      var tInv = el('tabInventario');
      if (tInv) tInv.style.display = 'none';
    }
    if (!ctx.can_edit_cre) {
      var tCre = el('tabCre');
      if (tCre) tCre.style.display = 'none';
    }
    if (!ctx.can_view_internal) {
      document.body.classList.remove('mode-roadmap');
      document.body.classList.add('mode-client');
      var btnRm = el('btnModeRoadmap');
      if (btnRm) btnRm.style.display = 'none';
    }
  }

  function el(id) { return document.getElementById(id); }

  function fmt(n, d) {
    var num = Number(n || 0);
    return num.toLocaleString('es-BO', { minimumFractionDigits: d, maximumFractionDigits: d });
  }

  // ─── Tabs ──────────────────────────────────────────────────────────────────
  document.querySelectorAll('.ac-tab').forEach(function (btn) {
    btn.addEventListener('click', function () {
      document.querySelectorAll('.ac-tab').forEach(function (b) { b.classList.remove('is-active'); });
      document.querySelectorAll('.ac-panel').forEach(function (p) { p.classList.remove('is-active'); });
      btn.classList.add('is-active');
      el(btn.dataset.tab).classList.add('is-active');
    });
  });

  // ─── 13 meses de facturas ──────────────────────────────────────────────────
  var billsGrid = el('billsGrid');
  for (var m = 1; m <= 13; m++) {
    var wrap = document.createElement('div');
    wrap.className = 'ac-field';
    wrap.innerHTML = '<label for="billM' + m + '">Mes ' + m + '</label>' +
      '<input id="billM' + m + '" class="bill-input" type="number" min="0" step="0.1" placeholder="—">';
    billsGrid.appendChild(wrap);
  }

  el('btnFillSampleBills').addEventListener('click', function () {
    var sample = [480, 495, 510, 520, 470, 440, 460, 490, 515, 530, 540, 525];
    document.querySelectorAll('.bill-input').forEach(function (inp, idx) {
      inp.value = idx < 12 ? String(sample[idx]) : '';
    });
  });

  // ─── Geolocation ───────────────────────────────────────────────────────────
  el('btnGeo').addEventListener('click', function () {
    if (!navigator.geolocation) return;
    navigator.geolocation.getCurrentPosition(function (pos) {
      el('cLat').value = pos.coords.latitude.toFixed(6);
      el('cLng').value = pos.coords.longitude.toFixed(6);
    });
  });

  // ─── Tipo de cambio BCB ────────────────────────────────────────────────────
  el('btnRefreshBcb').addEventListener('click', function () {
    var btn = el('btnRefreshBcb');
    btn.textContent = 'Consultando BCB...';
    fetch('/api/local/exchange-rate/refresh', { method: 'POST' })
      .then(function (r) { return r.json(); })
      .then(function (res) {
        if (res.data) {
          state.usdBob = res.data.usd_bob;
          el('fxNoteText').textContent = res.data.note;
          el('fxCustomInput').value = Number(res.data.usd_bob).toFixed(2);
          loadInventory();
        }
      })
      .finally(function () { btn.textContent = 'Actualizar desde BCB'; });
  });

  el('fxCustomInput').addEventListener('change', function () {
    var v = parseFloat(el('fxCustomInput').value);
    if (v > 1) state.usdBob = v;
  });

  // ─── Inventario ────────────────────────────────────────────────────────────
  function loadInventory() {
    return fetch('/api/local/inventory')
      .then(function (r) { return r.json(); })
      .then(function (res) {
        state.inventory = res.data || [];
        renderInventoryTable();
        populateBrandSelectors();
      });
  }

  function renderInventoryTable() {
    var wrap = el('invTableWrap');
    if (!state.inventory.length) {
      wrap.innerHTML = '<p style="color:#64748B;">No hay equipos cargados en inventario. Usa el formulario superior o el botón de plantilla de demostración.</p>';
      el('inventoryEmptyHint').style.display = 'inline-block';
      return;
    }
    el('inventoryEmptyHint').style.display = 'none';

    var html = '<table class="ac-table"><thead><tr>' +
      '<th>Categoría</th><th>Marca / Modelo</th><th>Specs</th><th>Moneda</th>' +
      '<th>Precio Producto (Costo)</th><th>Costo Final (Cliente)</th>' +
      '<th>Margen / Markup</th><th>Acciones</th>' +
      '</tr></thead><tbody>';

    state.inventory.forEach(function (entry) {
      var it = entry.item;
      var c = entry.computed;
      var specs = [];
      if (it.power_wp) specs.push(it.power_wp + ' Wp');
      if (it.width_m && it.height_m) specs.push((it.width_m * it.height_m).toFixed(2) + ' m²');
      if (it.efficiency_pct) specs.push(it.efficiency_pct + '%');
      if (it.rated_kw) specs.push(it.rated_kw + ' kW');
      if (it.capacity_kwh) specs.push(it.capacity_kwh + ' kWh');

      html += '<tr>' +
        '<td><strong>' + it.category.toUpperCase() + '</strong></td>' +
        '<td><strong>' + it.brand + '</strong><br><small>' + it.model + (it.sku ? ' · ' + it.sku : '') + '</small></td>' +
        '<td>' + (specs.join(' · ') || '—') + '</td>' +
        '<td>' + it.currency + '</td>' +
        '<td>$' + fmt(c.product_price_usd, 2) + '<br><small>Bs ' + fmt(c.product_price_bs, 2) + '</small></td>' +
        '<td><strong>$' + fmt(c.final_cost_usd, 2) + '</strong><br><small>Bs ' + fmt(c.final_cost_bs, 2) + '</small></td>' +
        '<td>Margen: ' + fmt(c.margin_pct, 1) + '%<br><small>Markup: ' + fmt(c.markup_pct, 1) + '%</small></td>' +
        '<td style="display:flex;gap:0.4rem;">' +
        '<button type="button" class="ac-btn-sm" data-edit="' + it.id + '">Editar</button>' +
        '<button type="button" class="ac-btn-sm danger" data-del="' + it.id + '">Borrar</button>' +
        '</td></tr>';
    });

    html += '</tbody></table>';
    wrap.innerHTML = html;

    wrap.querySelectorAll('[data-edit]').forEach(function (b) {
      b.addEventListener('click', function () {
        var found = state.inventory.find(function (e) { return e.item.id === b.dataset.edit; });
        if (found) fillInvForm(found.item);
      });
    });

    wrap.querySelectorAll('[data-del]').forEach(function (b) {
      b.addEventListener('click', function () {
        fetch('/api/local/inventory/' + encodeURIComponent(b.dataset.del), { method: 'DELETE' })
          .then(function () { loadInventory(); });
      });
    });
  }

  function fillInvForm(it) {
    el('invId').value = it.id || '';
    el('invCat').value = it.category || 'panel';
    el('invBrand').value = it.brand || '';
    el('invModel').value = it.model || '';
    el('invSku').value = it.sku || '';
    el('invCurrency').value = it.currency || 'USD';
    el('invProductPrice').value = it.product_price || 0;
    el('invFinalCost').value = it.final_cost || 0;
    el('invPowerWp').value = it.power_wp || '';
    el('invWidthM').value = it.width_m || '';
    el('invHeightM').value = it.height_m || '';
    el('invEff').value = it.efficiency_pct || '';
    el('invVoc').value = it.voc_v || '';
    el('invVmp').value = it.vmp_v || '';
    el('invIsc').value = it.isc_a || '';
    el('invImp').value = it.imp_a || '';
    el('invRatedKw').value = it.rated_kw || '';
    el('invMpptMin').value = it.mppt_min_v || '';
    el('invMpptMax').value = it.mppt_max_v || '';
    el('invMaxV').value = it.max_input_v || '';
    el('invBatKwh').value = it.capacity_kwh || '';
    el('invDod').value = it.dod_pct || '';
  }

  function numOrNull(id) {
    var v = parseFloat(el(id).value);
    return isNaN(v) ? null : v;
  }

  el('invForm').addEventListener('submit', function (e) {
    e.preventDefault();
    var payload = {
      id: el('invId').value || null,
      category: el('invCat').value,
      brand: el('invBrand').value,
      model: el('invModel').value,
      sku: el('invSku').value,
      currency: el('invCurrency').value,
      product_price: parseFloat(el('invProductPrice').value) || 0,
      final_cost: parseFloat(el('invFinalCost').value) || 0,
      power_wp: numOrNull('invPowerWp'),
      width_m: numOrNull('invWidthM'),
      height_m: numOrNull('invHeightM'),
      efficiency_pct: numOrNull('invEff'),
      voc_v: numOrNull('invVoc'),
      vmp_v: numOrNull('invVmp'),
      isc_a: numOrNull('invIsc'),
      imp_a: numOrNull('invImp'),
      rated_kw: numOrNull('invRatedKw'),
      mppt_min_v: numOrNull('invMpptMin'),
      mppt_max_v: numOrNull('invMpptMax'),
      max_input_v: numOrNull('invMaxV'),
      capacity_kwh: numOrNull('invBatKwh'),
      dod_pct: numOrNull('invDod')
    };
    fetch('/api/local/inventory', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(payload)
    }).then(function () {
      el('invForm').reset();
      el('invId').value = '';
      loadInventory();
    });
  });

  el('btnResetInvForm').addEventListener('click', function () {
    el('invForm').reset();
    el('invId').value = '';
  });

  el('btnLoadDemoInventory').addEventListener('click', function () {
    var demos = [
      { category: 'panel', brand: 'Longi', model: 'Hi-MO 6 580W (Ref.)', sku: 'DEMO-PAN-A', currency: 'USD', product_price: 95, final_cost: 145, power_wp: 580, width_m: 1.134, height_m: 2.278, efficiency_pct: 22.5, voc_v: 52.2, vmp_v: 44.1, isc_a: 14.0, imp_a: 13.16 },
      { category: 'panel', brand: 'Jinko Solar', model: 'Tiger Neo 550W (Ref.)', sku: 'DEMO-PAN-B', currency: 'USD', product_price: 85, final_cost: 130, power_wp: 550, width_m: 1.134, height_m: 2.278, efficiency_pct: 21.3, voc_v: 49.6, vmp_v: 41.6, isc_a: 14.0, imp_a: 13.22 },
      { category: 'inverter', brand: 'Huawei', model: 'SUN2000-6KTL (Ref.)', sku: 'DEMO-INV-A', currency: 'USD', product_price: 820, final_cost: 1250, rated_kw: 6, max_dc_kw: 9, mppt_min_v: 90, mppt_max_v: 560, max_input_v: 600, max_input_a: 25, efficiency_pct: 98.4 },
      { category: 'inverter', brand: 'Growatt', model: 'MIN 6000TL-X (Ref.)', sku: 'DEMO-INV-B', currency: 'USD', product_price: 650, final_cost: 980, rated_kw: 6, max_dc_kw: 8.4, mppt_min_v: 80, mppt_max_v: 550, max_input_v: 550, max_input_a: 26, efficiency_pct: 97.6 },
      { category: 'battery', brand: 'Pylontech', model: 'US5000 4.8kWh (Ref.)', sku: 'DEMO-BAT-A', currency: 'USD', product_price: 950, final_cost: 1400, capacity_kwh: 4.8, voltage_v: 48, dod_pct: 90, round_trip_eff_pct: 95 }
    ];
    Promise.all(demos.map(function (d) {
      return fetch('/api/local/inventory', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(d)
      });
    })).then(function () { loadInventory(); });
  });

  function populateBrandSelectors() {
    var panels = state.inventory.filter(function (e) { return e.item.category === 'panel'; });
    var inverters = state.inventory.filter(function (e) { return e.item.category === 'inverter'; });
    var batteries = state.inventory.filter(function (e) { return e.item.category === 'battery'; });

    document.querySelectorAll('.ac-slot').forEach(function (slotEl, slotIdx) {
      var pSel = slotEl.querySelector('.slot-panel');
      var iSel = slotEl.querySelector('.slot-inverter');
      var bSel = slotEl.querySelector('.slot-battery');

      pSel.innerHTML = panels.map(function (e, i) {
        var it = e.item;
        return '<option value="' + it.id + '"' + (i === (slotIdx % Math.max(panels.length, 1)) ? ' selected' : '') + '>' +
          it.brand + ' ' + it.model + ' (' + (it.power_wp || 0) + 'W · $' + fmt(e.computed.final_cost_usd, 0) + ')</option>';
      }).join('') || '<option value="">Sin paneles en inventario</option>';

      iSel.innerHTML = inverters.map(function (e, i) {
        var it = e.item;
        return '<option value="' + it.id + '"' + (i === (slotIdx % Math.max(inverters.length, 1)) ? ' selected' : '') + '>' +
          it.brand + ' ' + it.model + ' (' + (it.rated_kw || 0) + 'kW · $' + fmt(e.computed.final_cost_usd, 0) + ')</option>';
      }).join('') || '<option value="">Sin inversores en inventario</option>';

      bSel.innerHTML = '<option value="">Sin batería (On-Grid)</option>' +
        batteries.map(function (e) {
          var it = e.item;
          return '<option value="' + it.id + '">' + it.brand + ' ' + it.model + ' (' + (it.capacity_kwh || 0) + 'kWh)</option>';
        }).join('');
    });
  }

  // ─── CRE Tarifas Santa Cruz ────────────────────────────────────────────────
  function loadCreProfiles() {
    return fetch('/api/local/cre-tariffs')
      .then(function (r) { return r.json(); })
      .then(function (res) {
        state.creProfiles = res.data || [];
        var cSel = el('cCreSelect');
        var eSel = el('creEditSelect');
        var opts = state.creProfiles.map(function (p) {
          return '<option value="' + p.id + '">' + p.name + '</option>';
        }).join('');
        cSel.innerHTML = opts;
        eSel.innerHTML = opts;
        if (state.creProfiles.length) {
          state.currentCre = JSON.parse(JSON.stringify(state.creProfiles[0]));
          fillCreEditor(state.currentCre);
        }
      });
  }

  function fillCreEditor(p) {
    el('creId').value = p.id;
    el('creName').value = p.name;
    el('creCategory').value = p.category;
    el('creFixed').value = p.fixed_charge_bs;
    el('creDemand').value = p.demand_charge_bs_kw;
    el('creNonDisp').value = p.non_displaceable_pct;
    el('creSelfCons').value = p.self_consumption_pct;
    el('creExport').value = p.export_credit_bs_kwh;
    renderCreTiers(p.tiers || []);
  }

  function renderCreTiers(tiers) {
    var wrap = el('creTiersWrap');
    wrap.innerHTML = tiers.map(function (t, idx) {
      return '<div style="display:flex;gap:0.5rem;align-items:center;">' +
        '<input type="number" class="cre-tier-limit" placeholder="Sin límite (último)" value="' + (t.up_to_kwh === null ? '' : t.up_to_kwh) + '" style="width:160px;padding:0.45rem;border:1px solid #CBD5E1;border-radius:6px;">' +
        '<span>kWh →</span>' +
        '<input type="number" step="0.01" class="cre-tier-rate" value="' + t.rate_bs_kwh + '" style="width:110px;padding:0.45rem;border:1px solid #CBD5E1;border-radius:6px;">' +
        '<span>Bs/kWh</span>' +
        '<button type="button" class="ac-btn-sm danger" data-del-tier="' + idx + '">X</button>' +
        '</div>';
    }).join('');
    wrap.querySelectorAll('[data-del-tier]').forEach(function (b) {
      b.addEventListener('click', function () {
        var tiersNow = readCreTiersFromDom();
        tiersNow.splice(parseInt(b.dataset.delTier, 10), 1);
        renderCreTiers(tiersNow);
      });
    });
  }

  function readCreTiersFromDom() {
    var rows = [];
    document.querySelectorAll('#creTiersWrap > div').forEach(function (row) {
      var limRaw = row.querySelector('.cre-tier-limit').value.trim();
      var rate = parseFloat(row.querySelector('.cre-tier-rate').value) || 0;
      rows.push({ up_to_kwh: limRaw === '' ? null : parseFloat(limRaw), rate_bs_kwh: rate });
    });
    return rows;
  }

  function readCurrentCreProfile() {
    if (el('creName').value.trim()) {
      return {
        id: el('creId').value.trim() || 'cre-custom',
        name: el('creName').value.trim(),
        category: el('creCategory').value,
        fixed_charge_bs: parseFloat(el('creFixed').value) || 0,
        demand_charge_bs_kw: parseFloat(el('creDemand').value) || 0,
        non_displaceable_pct: parseFloat(el('creNonDisp').value) || 0,
        self_consumption_pct: parseFloat(el('creSelfCons').value) || 65,
        export_credit_bs_kwh: parseFloat(el('creExport').value) || 0,
        tiers: readCreTiersFromDom()
      };
    }
    return state.creProfiles[0];
  }

  el('cCreSelect').addEventListener('change', function () {
    var found = state.creProfiles.find(function (p) { return p.id === el('cCreSelect').value; });
    if (found) {
      el('creEditSelect').value = found.id;
      fillCreEditor(found);
    }
  });
  el('creEditSelect').addEventListener('change', function () {
    var found = state.creProfiles.find(function (p) { return p.id === el('creEditSelect').value; });
    if (found) {
      el('cCreSelect').value = found.id;
      fillCreEditor(found);
    }
  });

  el('btnAddCreTier').addEventListener('click', function () {
    var tiers = readCreTiersFromDom();
    tiers.push({ up_to_kwh: null, rate_bs_kwh: 1.0 });
    renderCreTiers(tiers);
  });

  el('btnSaveCreProfile').addEventListener('click', function () {
    var profile = readCurrentCreProfile();
    fetch('/api/local/cre-tariffs', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(profile)
    }).then(function () { loadCreProfiles(); });
  });

  // ─── Ejecutar cálculo de cotización admin/equipo ───────────────────────────
  el('btnRunAdminQuote').addEventListener('click', function () {
    el('quoteErrorMsg').textContent = '';
    var bills = [];
    document.querySelectorAll('.bill-input').forEach(function (inp) {
      if (inp.value.trim() !== '') bills.push(parseFloat(inp.value) || 0);
    });

    var options = [];
    document.querySelectorAll('.ac-slot').forEach(function (slotEl, idx) {
      if (idx === 2 && slotEl.querySelector('.slot-enabled').value !== 'yes') return;
      var panelId = slotEl.querySelector('.slot-panel').value;
      var invId = slotEl.querySelector('.slot-inverter').value;
      var batId = slotEl.querySelector('.slot-battery').value || null;
      var ovRaw = slotEl.querySelector('.slot-override').value.trim();
      if (!panelId || !invId) return;
      options.push({
        label: slotEl.querySelector('.slot-label').value || ('Opción ' + (idx + 1)),
        panel_id: panelId,
        inverter_id: invId,
        battery_id: batId,
        labor_usd: parseFloat(slotEl.querySelector('.slot-labor').value) || 0,
        extra_bos_usd: parseFloat(slotEl.querySelector('.slot-bos').value) || 0,
        override_panels: ovRaw ? parseInt(ovRaw, 10) : null
      });
    });

    var payload = {
      site: {
        client_name: el('cClient').value || 'Cliente RENIU',
        project_name: el('cProject').value || 'Proyecto Solar',
        department: el('cDept').value,
        municipality: el('cMuni').value,
        address: el('cAddress').value || 'Santa Cruz, Bolivia',
        latitude: numOrNull('cLat'),
        longitude: numOrNull('cLng'),
        property_type: el('cProperty').value,
        roof_type: el('cRoof').value,
        tilt_deg: parseFloat(el('cTilt').value) || 15,
        azimuth_deg: parseFloat(el('cAzimuth').value) || 0,
        available_area_m2: parseFloat(el('cAvailArea').value) || 0,
        mounting_spacing_factor: parseFloat(el('cSpacing').value) || 1.18
      },
      system_type: el('cSysType').value,
      unit: el('cUnit').value,
      monthly_bills: bills,
      peak_demand_kw: parseFloat(el('cDemand').value) || 0,
      coverage_pct: parseFloat(el('cCoverage').value) || 100,
      performance_ratio: parseFloat(el('cPr').value) || 0.80,
      autonomy_hours: parseFloat(el('cAutonomy').value) || 24,
      cre_profile: readCurrentCreProfile(),
      custom_usd_bob: parseFloat(el('fxCustomInput').value) || null,
      options: options
    };

    fetch('/api/local/admin-quote/calculate', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(payload)
    })
      .then(function (r) { return r.json(); })
      .then(function (res) {
        if (!res.success) {
          el('quoteErrorMsg').textContent = res.error || 'Error en cálculo';
          return;
        }
        state.lastResult = res;
        renderQuoteOutput(res);
        loadHistory();
      })
      .catch(function (err) {
        el('quoteErrorMsg').textContent = 'Error de red: ' + err;
      });
  });

  // ─── Renderizado de resultados, gráficas SVG y hoja de ruta ────────────────
  function renderQuoteOutput(res) {
    el('adminQuoteOutput').style.display = 'block';
    var s = res.summary;
    var comps = res.comparisons;
    var fx = res.exchange_rate.usd_bob;

    el('quoteSummaryKpis').innerHTML =
      '<div class="ac-kpi"><strong>' + fmt(s.daily_consumption_kwh, 2) + ' kWh/día</strong><span>Consumo diario (facturas)</span></div>' +
      '<div class="ac-kpi"><strong>' + fmt(s.required_daily_collection_kwh, 2) + ' kWh/día</strong><span>Recolección solar necesaria</span></div>' +
      '<div class="ac-kpi"><strong>' + fmt(s.hsp_design, 2) + ' HSP</strong><span>Mes crítico sitio (promedio ' + fmt(s.hsp_annual_avg, 2) + ')</span></div>' +
      '<div class="ac-kpi"><strong>' + fmt(s.required_kwp_reference, 2) + ' kWp</strong><span>Potencia FV de referencia</span></div>' +
      '<div class="ac-kpi"><strong>Bs ' + fmt(fx, 2) + '/USD</strong><span>' + (res.exchange_rate.bcb_live ? 'TCO BCB en vivo' : 'TCO aplicado') + '</span></div>';

    // Tabla comparativa de marcas
    var tbl = '<table class="ac-table"><thead><tr>' +
      '<th>Concepto</th>' +
      comps.map(function (c) { return '<th>' + c.label + ' — ' + c.panel_brand + '</th>'; }).join('') +
      '</tr></thead><tbody>';

    function row(title, fn, cls) {
      return '<tr class="' + (cls || '') + '"><td><strong>' + title + '</strong></td>' +
        comps.map(function (c) { return '<td>' + fn(c) + '</td>'; }).join('') + '</tr>';
    }

    tbl += row('Panel solar', function (c) { return c.panel_brand + ' ' + c.panel_model + ' (' + c.num_panels + ' und)'; });
    tbl += row('Inversor', function (c) { return c.inverter_brand + ' ' + c.inverter_model + ' (' + c.num_inverters + ' und)'; });
    tbl += row('Potencia instalada', function (c) { return fmt(c.installed_kwp, 2) + ' kWp'; });
    tbl += row('Área neta / montaje (m²)', function (c) {
      return fmt(c.net_panel_area_m2, 1) + ' m² netos · <strong>' + fmt(c.mounting_area_m2, 1) + ' m² montaje</strong> ' +
        (c.fits_available_area ? '<span class="ac-badge ok">Cabe</span>' : '<span class="ac-badge err">Excede techo</span>');
    });
    tbl += row('Eficiencia módulo / PR', function (c) { return fmt(c.panel_efficiency_pct, 1) + '% / PR ' + fmt(c.effective_pr_pct, 0) + '%'; });
    tbl += row('Recolección diaria / anual', function (c) { return fmt(c.daily_production_kwh, 1) + ' kWh/día (' + fmt(c.annual_production_kwh, 0) + ' kWh/año)'; });
    tbl += row('Precio producto (interno)', function (c) { return '$' + fmt(c.product_cost_usd, 2) + ' (Bs ' + fmt(c.product_cost_bs, 0) + ')'; }, 'hide-in-client');
    tbl += row('Margen / Markup', function (c) { return fmt(c.margin_pct, 1) + '% / ' + fmt(c.markup_pct, 1) + '% ($' + fmt(c.profit_usd, 0) + ')'; }, 'hide-in-client');
    tbl += row('Costo final cliente', function (c) { return '<strong>$' + fmt(c.final_price_usd, 2) + ' USD</strong><br><small>Bs ' + fmt(c.final_price_bs, 0) + '</small>'; });
    tbl += row('Factura CRE antes → después', function (c) { return 'Bs ' + fmt(c.cre_bill_without_solar_bs, 0) + ' → <strong>Bs ' + fmt(c.cre_bill_with_solar_bs, 0) + '</strong>'; });
    tbl += row('Ahorro mensual / anual', function (c) { return 'Bs ' + fmt(c.monthly_savings_bs, 0) + '/mes ($' + fmt(c.annual_savings_usd, 0) + '/año)'; });
    tbl += row('Retorno (ROI) / VAN / TIR', function (c) {
      var pb = c.financial.simple_payback_years ? fmt(c.financial.simple_payback_years, 1) + ' años' : '—';
      var tir = c.financial.irr_tir_pct ? fmt(c.financial.irr_tir_pct, 1) + '%' : '—';
      return '<strong>' + pb + '</strong> · ROI ' + fmt(c.financial.roi_pct, 0) + '%<br><small>VAN $' + fmt(c.financial.npv_van_usd, 0) + ' · TIR ' + tir + '</small>';
    });
    tbl += row('Compatibilidad strings', function (c) {
      return c.roadmap.validation.can_approve
        ? '<span class="ac-badge ok">Compatible</span>'
        : '<span class="ac-badge err">Revisar</span>';
    });
    tbl += '</tbody></table>';
    el('comparisonTableWrap').innerHTML = tbl;

    renderProductionChart(s.monthly_kwh_series, comps);
    renderEfficiencyChart(comps);
    renderRoiChart(comps);
    renderRoadmap(comps);
  }

  // ─── Gráfica 1: Producción mensual vs consumo ──────────────────────────────
  function renderProductionChart(billSeries, comps) {
    var months = ['Ene', 'Feb', 'Mar', 'Abr', 'May', 'Jun', 'Jul', 'Ago', 'Sep', 'Oct', 'Nov', 'Dic'];
    var avgBill = billSeries.reduce(function (a, b) { return a + b; }, 0) / Math.max(billSeries.length, 1);
    var maxVal = avgBill;
    comps.forEach(function (c) {
      c.monthly_production_series.forEach(function (v) { if (v > maxVal) maxVal = v; });
    });
    maxVal = Math.max(maxVal * 1.15, 10);

    var w = 540, h = 230, padL = 42, padB = 28, padT = 16;
    var plotW = w - padL - 12, plotH = h - padB - padT;
    var colors = ['#139A5B', '#053373', '#D97706'];

    var svg = '<svg viewBox="0 0 ' + w + ' ' + h + '" style="width:100%;height:auto;">';
    var avgY = padT + plotH - (avgBill / maxVal) * plotH;
    svg += '<line x1="' + padL + '" y1="' + avgY.toFixed(1) + '" x2="' + (w - 10) + '" y2="' + avgY.toFixed(1) + '" stroke="#DC2626" stroke-dasharray="4 3" stroke-width="1.5"/>';
    svg += '<text x="' + (w - 12) + '" y="' + (avgY - 4).toFixed(1) + '" text-anchor="end" font-size="9" fill="#DC2626">Consumo prom. ' + fmt(avgBill, 0) + ' kWh</text>';

    var grpW = plotW / 12;
    var barW = Math.max(4, (grpW - 8) / comps.length);

    for (var i = 0; i < 12; i++) {
      var x0 = padL + i * grpW + 4;
      comps.forEach(function (c, ci) {
        var val = c.monthly_production_series[i] || 0;
        var bh = (val / maxVal) * plotH;
        var y = padT + plotH - bh;
        svg += '<rect x="' + (x0 + ci * barW).toFixed(1) + '" y="' + y.toFixed(1) + '" width="' + (barW - 1).toFixed(1) + '" height="' + bh.toFixed(1) + '" fill="' + colors[ci % colors.length] + '" rx="2"/>';
      });
      svg += '<text x="' + (x0 + (grpW - 8) / 2).toFixed(1) + '" y="' + (h - 8) + '" text-anchor="middle" font-size="9" fill="#475569">' + months[i] + '</text>';
    }
    svg += '</svg><div style="display:flex;gap:1rem;flex-wrap:wrap;font-size:0.78rem;margin-top:0.35rem;">' +
      comps.map(function (c, ci) { return '<span style="color:' + colors[ci % colors.length] + ';font-weight:700;">■ ' + c.label + ' (' + c.panel_brand + ')</span>'; }).join('') +
      '</div>';
    el('chartProduction').innerHTML = svg;
  }

  // ─── Gráfica 2: Eficiencia del sistema ─────────────────────────────────────
  function renderEfficiencyChart(comps) {
    var html = '<div style="display:grid;gap:0.6rem;">';
    var colors = ['#139A5B', '#053373', '#D97706'];
    comps.forEach(function (c, ci) {
      html += '<div style="border-bottom:1px solid #E8EEF4;padding-bottom:0.5rem;">' +
        '<strong style="color:' + colors[ci % colors.length] + ';font-size:0.86rem;">' + c.label + ' — ' + c.panel_brand + ' + ' + c.inverter_brand + '</strong>';
      c.efficiency_cascade.forEach(function (st) {
        html += '<div style="display:flex;align-items:center;gap:0.5rem;font-size:0.78rem;margin-top:0.25rem;">' +
          '<span style="width:170px;">' + st.label + '</span>' +
          '<div style="flex:1;background:#E8EEF4;height:10px;border-radius:999px;overflow:hidden;">' +
          '<div style="width:' + Math.min(st.factor_pct, 100) + '%;height:100%;background:' + colors[ci % colors.length] + ';"></div></div>' +
          '<strong style="width:45px;text-align:right;">' + fmt(st.factor_pct, 1) + '%</strong></div>';
      });
      html += '</div>';
    });
    html += '</div>';
    el('chartEfficiency').innerHTML = html;
  }

  // ─── Gráfica 3: Flujo de caja acumulado (ROI 25 años) ─────────────────────
  function renderRoiChart(comps) {
    var minY = 0, maxY = 1000;
    comps.forEach(function (c) {
      if (-c.final_price_usd < minY) minY = -c.final_price_usd;
      c.financial.cash_flows.forEach(function (cf) {
        if (cf.cumulative_cash_flow_usd > maxY) maxY = cf.cumulative_cash_flow_usd;
        if (cf.cumulative_cash_flow_usd < minY) minY = cf.cumulative_cash_flow_usd;
      });
    });

    var w = 780, h = 230, padL = 62, padB = 26, padT = 16;
    var plotW = w - padL - 18, plotH = h - padB - padT;
    var span = Math.max(maxY - minY, 100);
    function yPos(val) { return padT + plotH - ((val - minY) / span) * plotH; }

    var colors = ['#139A5B', '#053373', '#D97706'];
    var zeroY = yPos(0);
    var svg = '<svg viewBox="0 0 ' + w + ' ' + h + '" style="width:100%;height:auto;">';
    svg += '<line x1="' + padL + '" y1="' + zeroY.toFixed(1) + '" x2="' + (w - 15) + '" y2="' + zeroY.toFixed(1) + '" stroke="#94A3B8" stroke-dasharray="4 3" stroke-width="1.2"/>';
    svg += '<text x="' + (padL - 5) + '" y="' + (zeroY + 3).toFixed(1) + '" text-anchor="end" font-size="9" fill="#475569">$0</text>';

    comps.forEach(function (c, ci) {
      var pts = ['0:' + (-c.final_price_usd)];
      c.financial.cash_flows.forEach(function (cf) { pts.push(cf.year + ':' + cf.cumulative_cash_flow_usd); });
      var pathD = pts.map(function (p, idx) {
        var parts = p.split(':');
        var yr = parseFloat(parts[0]);
        var val = parseFloat(parts[1]);
        var x = padL + (yr / 25) * plotW;
        var y = yPos(val);
        return (idx === 0 ? 'M' : 'L') + x.toFixed(1) + ' ' + y.toFixed(1);
      }).join(' ');
      svg += '<path d="' + pathD + '" fill="none" stroke="' + colors[ci % colors.length] + '" stroke-width="2.5"/>';
    });

    [0, 5, 10, 15, 20, 25].forEach(function (yr) {
      var x = padL + (yr / 25) * plotW;
      svg += '<text x="' + x.toFixed(1) + '" y="' + (h - 6) + '" text-anchor="middle" font-size="9" fill="#475569">Año ' + yr + '</text>';
    });
    svg += '</svg><div style="display:flex;gap:1rem;flex-wrap:wrap;font-size:0.78rem;margin-top:0.35rem;">' +
      comps.map(function (c, ci) {
        var pb = c.financial.simple_payback_years ? fmt(c.financial.simple_payback_years, 1) + ' años' : '—';
        return '<span style="color:' + colors[ci % colors.length] + ';font-weight:700;">— ' + c.label + ' (' + c.panel_brand + '): retorno en ' + pb + '</span>';
      }).join('') + '</div>';
    el('chartRoi').innerHTML = svg;
  }

  // ─── Hoja de Ruta Técnica ──────────────────────────────────────────────────
  function renderRoadmap(comps) {
    var html = '<div class="ac-grid-2">';
    comps.forEach(function (c) {
      var r = c.roadmap;
      var valNotes = (r.validation.compatibility.errors || []).concat(r.validation.compatibility.warnings || []);
      html += '<div style="border:1px solid #CBD5E1;border-radius:10px;padding:1rem;background:#F8FAFC;">' +
        '<h3 style="color:#053373;margin-bottom:0.5rem;">' + c.label + ': ' + c.panel_brand + ' + ' + c.inverter_brand + '</h3>' +
        '<p style="font-size:0.84rem;"><strong>Ubicación GPS:</strong> <a href="' + r.google_maps_url + '" target="_blank" style="color:#139A5B;font-weight:700;">Abrir en Google Maps ↗</a></p>' +
        '<p style="font-size:0.84rem;"><strong>Cubierta:</strong> ' + r.roof_type + ' · Inclinación ' + r.tilt_deg + '° · Azimut ' + r.azimuth_deg + '°</p>' +
        '<p style="font-size:0.84rem;"><strong>Strings:</strong> ' + r.num_strings + ' string(s) × ' + r.panels_per_string + ' paneles · Voc=' + r.string_voc_v + 'V · Vmp=' + r.string_vmp_v + 'V · Isc=' + r.string_isc_a + 'A</p>' +
        (valNotes.length ? '<div class="ac-badge warn" style="margin:0.4rem 0;">' + valNotes.join(' | ') + '</div>' : '') +
        '<ul style="margin:0.65rem 0 0 1.2rem;font-size:0.82rem;display:grid;gap:0.25rem;">' +
        r.mounting_checklist.map(function (step) { return '<li>' + step + '</li>'; }).join('') +
        '</ul></div>';
    });
    html += '</div>';
    el('roadmapContent').innerHTML = html;
  }

  // ─── Modo cliente vs hoja de ruta + Print ──────────────────────────────────
  el('btnModeClient').addEventListener('click', function () {
    document.body.classList.remove('mode-roadmap');
    document.body.classList.add('mode-client');
    el('btnModeClient').classList.add('blue');
    el('btnModeRoadmap').classList.remove('blue');
  });
  el('btnModeRoadmap').addEventListener('click', function () {
    document.body.classList.remove('mode-client');
    document.body.classList.add('mode-roadmap');
    el('btnModeRoadmap').classList.add('blue');
    el('btnModeClient').classList.remove('blue');
  });
  el('btnPrintQuote').addEventListener('click', function () { window.print(); });

  // ─── Historial de cotizaciones ─────────────────────────────────────────────
  function loadHistory() {
    return fetch('/api/local/admin-quote/history')
      .then(function (r) { return r.json(); })
      .then(function (res) {
        state.history = res.data || [];
        renderHistoryTable();
      })
      .catch(function () {});
  }

  function renderHistoryTable() {
    var wrap = el('historyTableWrap');
    if (!wrap) return;
    var q = (el('histSearch') && el('histSearch').value || '').trim().toLowerCase();
    var rows = state.history.filter(function (h) {
      if (!q) return true;
      return (h.quote_code || '').toLowerCase().indexOf(q) !== -1 ||
        (h.client_name || '').toLowerCase().indexOf(q) !== -1 ||
        (h.project_name || '').toLowerCase().indexOf(q) !== -1;
    });
    if (!rows.length) {
      wrap.innerHTML = '<p style="color:#64748B;">No hay cotizaciones guardadas aún.</p>';
      return;
    }

    var html = '<table class="ac-table"><thead><tr>' +
      '<th>Código</th><th>Cliente / Proyecto</th><th>Ubicación</th><th>Sistema</th>' +
      '<th>Marcas comparadas</th><th>Elaborado por</th><th>Fecha</th><th>Acción</th>' +
      '</tr></thead><tbody>';

    rows.forEach(function (h) {
      var brands = (h.comparisons || []).map(function (c) {
        return c.panel_brand + ' ($' + fmt(c.final_price_usd, 0) + ')';
      }).join(' vs ');
      html += '<tr>' +
        '<td><strong>' + h.quote_code + '</strong></td>' +
        '<td><strong>' + h.client_name + '</strong><br><small>' + h.project_name + '</small></td>' +
        '<td>' + h.municipality + ', ' + h.department + '</td>' +
        '<td>' + h.system_type + '</td>' +
        '<td>' + (brands || '—') + '</td>' +
        '<td>' + h.created_by_name + '</td>' +
        '<td><small>' + (h.created_at || '').slice(0, 16).replace('T', ' ') + '</small></td>' +
        '<td><button type="button" class="ac-btn-sm blue" data-open-quote="' + h.id + '">Ver cotización</button></td>' +
        '</tr>';
    });

    html += '</tbody></table>';
    wrap.innerHTML = html;

    wrap.querySelectorAll('[data-open-quote]').forEach(function (b) {
      b.addEventListener('click', function () {
        var found = state.history.find(function (x) { return x.id === b.dataset.openQuote; });
        if (!found) return;
        var reconstructed = {
          success: true,
          quote_code: found.quote_code,
          exchange_rate: { usd_bob: found.usd_bob, bcb_live: false },
          summary: found.summary,
          comparisons: found.comparisons
        };
        document.querySelector('.ac-tab[data-tab="panel-cotizador"]').click();
        renderQuoteOutput(reconstructed);
      });
    });
  }

  if (el('histSearch')) el('histSearch').addEventListener('input', renderHistoryTable);
  if (el('btnReloadHistory')) el('btnReloadHistory').addEventListener('click', loadHistory);

  if (window.location.pathname.indexOf('/inventario') !== -1) {
    var invTab = document.querySelector('.ac-tab[data-tab="panel-inventario"]');
    if (invTab) invTab.click();
  }

  // Init: verificar permisos reales de sesión primero
  fetch('/api/local/session-context')
    .then(function (r) { return r.json(); })
    .then(function (res) { if (res.data) applyAccessRestrictions(res.data); })
    .catch(function () {});
  loadInventory();
  loadCreProfiles();
  loadHistory();
})();
