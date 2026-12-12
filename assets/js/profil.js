// Page de profil : suivi de la collecte et filtres de la liste des dépôts.
(function () {
  // 1. Suivi : interroge /etat toutes les 2 s et recharge quand de nouvelles données arrivent.
  var bandeau = document.querySelector('[data-etat]');
  if (bandeau) {
    var login = bandeau.getAttribute('data-etat');
    var texte = document.getElementById('bandeau-texte');
    var avant = null;
    var suivre = function () {
      fetch((document.documentElement.lang === 'en' ? '/en' : '') + '/u/' + encodeURIComponent(login) + '/etat', { cache: 'no-store' })
        .then(function (r) { return r.json(); })
        .then(function (j) {
          if (texte && j.texte) texte.textContent = j.texte;
          var fin = !j.en_cours;
          if (avant !== null && (j.annees !== avant.annees || j.detail !== avant.detail || fin)) {
            location.reload();
            return;
          }
          if (avant === null) avant = { annees: j.annees, detail: j.detail };
          if (!fin) setTimeout(suivre, 2000);
        })
        .catch(function () { setTimeout(suivre, 5000); });
    };
    setTimeout(suivre, 1500);
  }

  // 2. Filtres des dépôts (sans JavaScript, la liste complète reste lisible).
  var form = document.querySelector('#depots form.filtres');
  if (form) {
    form.hidden = false;
    var lignes = Array.prototype.slice.call(document.querySelectorAll('#liste-depots .ligne'));
    var appliquer = function () {
      var l = form.langage.value, t = form.type.value, n = 0;
      lignes.forEach(function (x) {
        var ok = (!l || x.dataset.langage === l) && (!t || x.dataset.type === t);
        x.hidden = !ok;
        if (ok) n++;
      });
      form.compte.value = document.documentElement.lang === 'en' ? n + (n > 1 ? ' repositories' : ' repository') : n + (n > 1 ? ' dépôts' : ' dépôt');
    };
    form.addEventListener('change', appliquer);
    appliquer();
  }
})();
