// RENIU — formulario de cotización rápida por WhatsApp.
// Se carga al final de la home, cuando el formulario ya existe en el DOM.
(function () {
  function init() {
    var form = document.getElementById('whatsappForm');
    if (!form || form.dataset.bound === 'true') return;
    form.dataset.bound = 'true';

    form.addEventListener('submit', function (event) {
      event.preventDefault();

      var value = function (id) {
        var el = document.getElementById(id);
        return el ? el.value : '';
      };

      var nombre = value('nombre');
      var sector = value('sector');
      var servicio = value('servicio');
      var ciudad = value('ciudad');
      var detalle = value('detalle');

      var mensaje = 'Hola *Reniu S.R.L.*, me gustaría cotizar un proyecto:\n\n';
      mensaje += '*Cliente/Empresa:* ' + nombre + '\n';
      mensaje += '*Sector:* ' + sector + '\n';
      mensaje += '*Servicio:* ' + servicio + '\n';
      mensaje += '*Ubicación:* ' + ciudad + '\n';
      if (detalle.trim() !== '') {
        mensaje += '*Detalles:* ' + detalle + '\n';
      }

      var url = 'https://wa.me/59157519664?text=' + encodeURIComponent(mensaje);
      window.open(url, '_blank', 'noopener');
    });
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
