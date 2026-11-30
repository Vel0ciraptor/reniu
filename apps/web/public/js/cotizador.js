// RENIU — ajuste interactivo de paneles y baterías del cotizador.
// Recalcula producción, inversión, ROI y autonomía sin recargar la página.
// Los parámetros base llegan desde el cálculo Rust en atributos data-*.
(function () {
  function init() {
    var root = document.getElementById('quoteResult');
    if (!root || root.dataset.bound === 'true') return;
    root.dataset.bound = 'true';

    function readNumber(name) {
      var value = parseFloat(root.dataset[name]);
      return isNaN(value) ? 0 : value;
    }

    var mode = root.dataset.mode || 'ongrid';
    var panelWp = readNumber('panelWp');
    var panelArea = readNumber('panelArea');
    var annualProduction = readNumber('annualProduction');
    var annualConsumption = readNumber('annualConsumption');
    var dailyKwh = readNumber('dailyKwh');
    var criticalKwhDay = readNumber('criticalKwhDay');
    var tariff = readNumber('tariffUsd');
    var usdPerKwp = readNumber('usdPerKwp');
    var batteryUsdKwh = readNumber('batteryUsdKwh');
    var batteryUnitKwh = readNumber('batteryUnitKwh');
    var dod = readNumber('batteryDod') / 100;
    var eff = readNumber('batteryEff') / 100;
    var initialAutonomy = readNumber('initialAutonomy');
    var co2Factor = readNumber('co2Factor');

    var basePanels = parseInt(root.dataset.panels, 10) || 1;
    var perPanelAnnual = basePanels > 0 ? annualProduction / basePanels : 0;
    var initialMonthlyProduction = annualProduction / 12;

    var state = {
      panels: basePanels,
      batteries: parseInt(root.dataset.batteries, 10) || 0
    };

    function formatNum(value, decimals) {
      var options = { minimumFractionDigits: decimals, maximumFractionDigits: decimals };
      try {
        return value.toLocaleString('es-BO', options);
      } catch (error) {
        return value.toLocaleString('es', options);
      }
    }

    function bind(name, text) {
      var nodes = root.querySelectorAll('[data-bind="' + name + '"]');
      for (var i = 0; i < nodes.length; i += 1) {
        nodes[i].textContent = text;
      }
    }

    function autonomyText(hours) {
      if (hours <= 0) return 'Sin baterías';
      if (mode === 'offgrid') {
        return formatNum(hours / 24, 1) + ' días (' + formatNum(hours, 0) + ' h)';
      }
      return formatNum(hours, 0) + ' h';
    }

    function autonomyDelta(hours) {
      var diff = hours - initialAutonomy;
      if (Math.abs(diff) < 0.05) {
        return { text: 'Autonomía actual: ' + autonomyText(hours), trend: 0 };
      }

      var amount = mode === 'offgrid'
        ? formatNum(Math.abs(diff) / 24, 1) + ' días (' + formatNum(Math.abs(diff), 0) + ' h)'
        : formatNum(Math.abs(diff), 0) + ' h';

      return {
        text: (diff > 0 ? '+' : '−') + ' ' + amount + (diff > 0 ? ' más' : ' menos') + ' de autonomía',
        trend: diff > 0 ? 1 : -1
      };
    }

    function calc() {
      var panels = state.panels;
      var batteries = state.batteries;
      var kwp = (panels * panelWp) / 1000;
      var production = perPanelAnnual * panels;
      var monthly = production / 12;
      var coverage = annualConsumption > 0
        ? Math.min((production / annualConsumption) * 100, 200)
        : 0;
      var batteryKwh = batteries * batteryUnitKwh;
      var investmentMid = kwp * usdPerKwp + batteryKwh * batteryUsdKwh;
      var investmentLow = investmentMid * 0.9;
      var investmentHigh = investmentMid * 1.12;

      var savings;
      if (mode === 'offgrid') {
        savings = annualConsumption * 0.30;
      } else {
        savings = Math.min(production, annualConsumption) * tariff;
      }

      var payback = savings > 0 ? ((investmentLow + investmentHigh) / 2) / savings : 0;

      var autonomyHours = 0;
      if (mode === 'hybrid' && criticalKwhDay > 0) {
        autonomyHours = (batteryKwh * dod * 24 * eff) / criticalKwhDay;
      } else if (mode === 'offgrid' && dailyKwh > 0) {
        autonomyHours = (batteryKwh * dod * eff) / dailyKwh * 24;
      }

      return {
        panels: panels,
        batteries: batteries,
        kwp: kwp,
        monthly: monthly,
        coverage: coverage,
        batteryKwh: batteryKwh,
        investmentLow: investmentLow,
        investmentHigh: investmentHigh,
        savings: savings,
        payback: payback,
        autonomyHours: autonomyHours,
        area: panels * panelArea,
        co2: production * co2Factor
      };
    }

    function updateButtons() {
      var buttons = root.querySelectorAll('[data-step]');
      for (var i = 0; i < buttons.length; i += 1) {
        var button = buttons[i];
        var step = button.getAttribute('data-step');
        var delta = parseInt(button.getAttribute('data-delta'), 10);
        var value = state[step];
        var min = step === 'panels' ? 1 : 0;
        var max = step === 'panels' ? 500 : 100;
        button.disabled = (delta < 0 && value <= min) || (delta > 0 && value >= max);
      }
    }

    function render(values) {
      bind('panels', String(values.panels));
      bind('kwp', formatNum(values.kwp, 1));
      bind('batteries', String(values.batteries));
      bind('battery-kwh', formatNum(values.batteryKwh, 1));
      bind('production-month', formatNum(values.monthly, 0));
      bind('coverage', formatNum(values.coverage, 0) + ' %');
      bind('area', formatNum(values.area, 1));
      bind(
        'investment',
        'USD ' + formatNum(values.investmentLow, 0) + ' – ' + formatNum(values.investmentHigh, 0)
      );
      bind('savings', 'USD ' + formatNum(values.savings, 0));
      bind('payback', formatNum(values.payback, 1) + ' años');
      bind('co2', formatNum(values.co2, 1) + ' t');
      bind('autonomy', autonomyText(values.autonomyHours));

      var panelsValue = document.getElementById('qPanelsValue');
      if (panelsValue) panelsValue.textContent = String(values.panels);
      var batteriesValue = document.getElementById('qBatteriesValue');
      if (batteriesValue) batteriesValue.textContent = String(values.batteries);

      var panelsEffect = document.getElementById('qPanelsEffect');
      if (panelsEffect) {
        var diff = values.monthly - initialMonthlyProduction;
        panelsEffect.textContent = 'Producción: ' + formatNum(values.monthly, 0) + ' kWh/mes' +
          (Math.abs(diff) >= 0.5
            ? ' (' + (diff > 0 ? '+' : '−') + formatNum(Math.abs(diff), 0) + ' kWh/mes)'
            : '');
      }

      var batteriesEffect = document.getElementById('qBatteriesEffect');
      if (batteriesEffect) {
        var delta = autonomyDelta(values.autonomyHours);
        batteriesEffect.textContent = delta.text;
        batteriesEffect.classList.toggle('is-up', delta.trend > 0);
        batteriesEffect.classList.toggle('is-down', delta.trend < 0);
      }

      updateButtons();
    }

    root.querySelectorAll('[data-step]').forEach(function (button) {
      button.addEventListener('click', function () {
        var step = button.getAttribute('data-step');
        var delta = parseInt(button.getAttribute('data-delta'), 10);
        var min = step === 'panels' ? 1 : 0;
        var max = step === 'panels' ? 500 : 100;
        var next = state[step] + delta;
        if (next < min || next > max) return;
        state[step] = next;
        render(calc());
      });
    });

    render(calc());
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
