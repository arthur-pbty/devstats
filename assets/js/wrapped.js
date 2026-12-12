// Lecteur du Wrapped : avance automatique, toucher gauche/droite, appui long = pause, flèches du clavier.
(function () {
  var racine = document.getElementById('stories');
  if (!racine) return;
  var ecrans = Array.prototype.slice.call(racine.querySelectorAll('.ecran'));
  var barres = Array.prototype.slice.call(racine.querySelectorAll('.barres span'));
  var DUREE = 6000, i = -1, minuteur = null, reste = DUREE, debut = 0, pause = false;
  var reduit = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  function montrer(n) {
    n = Math.max(0, Math.min(ecrans.length - 1, n));
    i = n;
    ecrans.forEach(function (e, k) {
      e.classList.toggle('actif', k === n);
      if (k === n) e.removeAttribute('aria-hidden'); else e.setAttribute('aria-hidden', 'true');
    });
    barres.forEach(function (b, k) {
      b.classList.remove('actif');
      b.classList.toggle('vu', k < n);
      void b.offsetWidth; // relance l'animation de la barre
      if (k === n) b.classList.add('actif');
    });
    clearTimeout(minuteur);
    reste = DUREE;
    if (n < ecrans.length - 1) lancer(); // le récapitulatif ne défile pas
    else barres[n] && barres[n].classList.add('vu');
  }
  function lancer() {
    debut = Date.now();
    clearTimeout(minuteur);
    minuteur = setTimeout(function () { montrer(i + 1); }, reste);
  }
  function suspendre(oui) {
    if (oui === pause || i >= ecrans.length - 1) return;
    pause = oui;
    racine.classList.toggle('pause', oui);
    if (oui) { clearTimeout(minuteur); reste -= Date.now() - debut; } else lancer();
  }

  racine.style.setProperty('--duree', DUREE + 'ms');
  var appui = null, long = false;
  racine.querySelectorAll('.zone').forEach(function (z) {
    z.addEventListener('pointerdown', function () { long = false; appui = setTimeout(function () { long = true; suspendre(true); }, 250); });
    z.addEventListener('pointerup', function () { clearTimeout(appui); if (long) { suspendre(false); return; } montrer(i + (z.classList.contains('suivant') ? 1 : -1)); });
    z.addEventListener('pointerleave', function () { clearTimeout(appui); if (long) suspendre(false); });
    z.addEventListener('contextmenu', function (e) { e.preventDefault(); });
  });
  document.addEventListener('keydown', function (e) {
    if (e.key === 'ArrowRight' || e.key === ' ') { e.preventDefault(); montrer(i + 1); }
    else if (e.key === 'ArrowLeft') montrer(i - 1);
    else if (e.key === 'Escape') location.href = racine.querySelector('.fermer').href;
  });
  document.addEventListener('visibilitychange', function () { suspendre(document.hidden); });

  // Partage : fichier PNG via le menu de partage du téléphone, sinon téléchargement.
  var bouton = document.getElementById('partager');
  if (bouton && navigator.canShare) {
    var png = racine.getAttribute('data-png'), nom = racine.getAttribute('data-nom');
    fetch(png).then(function (r) { return r.blob(); }).then(function (b) {
      var f = new File([b], nom, { type: 'image/png' });
      if (!navigator.canShare({ files: [f] })) return;
      bouton.hidden = false;
      bouton.addEventListener('click', function () {
        navigator.share(document.documentElement.lang === 'en' ? { files: [f], title: 'My GitHub Wrapped', text: 'My GitHub activity on devstats.arthurp.fr' } : { files: [f], title: 'Mon GitHub Wrapped', text: 'Mon activité GitHub sur devstats.arthurp.fr' }).catch(function () {});
      });
    }).catch(function () {});
  }
  if (reduit) DUREE = 9000;
  montrer(0);
})();
