# Mathéo

La plante verte qui veille sur toi en bas de l’écran : boire, bouger, dormir. Pour macOS, Windows et
Linux (X11).

## En bref

| | |
|---|---|
| **Code** | ce dépôt, GitHub `Jellfedora/matheo` (public), branche `main` |
| **Téléchargement** | https://185.245.143.130/floor/matheo — la page de Mathéo sur floor |
| **Versions hébergées** | sur floor, API `https://185.245.143.130/floor/v1/matheo` : `GET /release`, `GET /files/:version/:name`, publication `PUT /releases/...` avec le jeton |
| **Archives** | `matheo-universal-apple-darwin.tar.gz` (Mathéo.app, Apple Silicon), `matheo-x86_64-pc-windows-msvc.zip` (matheo.exe), `matheo-x86_64-unknown-linux-gnu.tar.gz` (matheo) |
| **Signature** | chaque archive signée Ed25519 avec sa clé de release (secret `MATHEO_UPDATE_KEY`, aussi dans `~/.matheo-signing/update-ed25519.pem`) ; Mathéo vérifie empreinte et signature avant d’installer |
| **Signature macOS** | son certificat auto-signé (« Matheo Code Signing », dans `~/.matheo-signing`, secrets `MACOS_SIGN_P12` / `MACOS_SIGN_P12_PASSWORD`), sinon ad hoc |
| **Réglages sur le poste** | `settings.json`, `matheo.json` (sa place), `matheo-thirst.json`, `matheo-growth.json`, `matheo-quiet.json` dans le dossier de config (`~/Library/Application Support/Matheo`, `%APPDATA%\Matheo\config`, `~/.config/matheo`) |

## Ce qu’il fait

- Une bulle toutes les 30 min (souris active) : eau et mouvement en alternance ; un arrosoir avec l’eau.
- Arrosé : content, il grandit (une fleur du jour dès le 3ᵉ arrosage de la journée, partie le lendemain ; une feuille tous les 5 bons jours, jusqu’à 3). Oublié : il dépérit.
- Vendredi après 14 h : lunettes noires. Après 23 h : fatigué, « va te coucher ». 2 h sans pause : il insiste.
- En saison : bonnet et neige à Noël (1er–25 déc.), chapeau de fête et confettis au Nouvel an (31 déc.–2 janv.), nœud et cœurs à la Saint-Valentin, oreilles de lapin et œuf la semaine de Pâques, chapeau de sorcière et chauve-souris à Halloween (25–31 oct.).
- Caché sur un écran qu’une autre appli remplit (un film, un jeu).
- Son cadeau de Noël, cette année seulement (du 18 décembre 2026 au 5 janvier 2027 ; pas ouvert d’ici là, le paquet s’en va) : il demande « plutôt chien ou plutôt chat ? » (redemandé 15 min après sans réponse, ses conseils activés ou non), puis un paquet se pose à côté de lui (il le rappelle toutes les 45 min tant qu’il est fermé). Un clic l’ouvre : un chiot (dessiné en husky) ou un chaton en sort, et Mathéo demande son nom (bulle comme pour ton prénom ; son nom en étiquette quand le pointeur passe dessus). Il se balade au pied des écrans, s’assoit, dort, change d’écran (d’un saut vers celui d’à côté, par un terrier vers celui du dessus ou du dessous), va voir Mathéo ; un clic dessus, un cœur. Il reste. Tout ce qui le concerne est dans « Mon compagnon… », dans son menu : le renommer, le ranger ou le ressortir ; la page choisit aussi sa race (husky, golden retriever, dalmatien, beauceron, teckel (démesurément long), shar-pei (tout plissé) ; roux, siamois, chartreux, bengal ; ou un bébé dragon, qui crache une petite flamme quand on le caresse) et passe de l’un à l’autre (chien, chat et dragon gardent chacun leur nom), et en donne un à qui n’a pas eu le cadeau (pendant ces jours-là, dans le paquet ; sinon tout de suite) (`src/overlay/pet.rs`, réglage `gift`).
- Lancé loin de sa place (plus de 120 points, sur le même écran), le chiot court chercher Mathéo, le prend par une feuille et le ramène ; posé doucement, c’est sa nouvelle place. Le bébé dragon fait pareil ; le chaton regarde.
- Son jouet : un os pour le chien, une pelote de laine pour le chat, une pièce d’or pour le dragon, à attraper et lancer à la souris (d’un écran à l’autre aussi). L’animal court après et devient fou 15 secondes (il guette, bondit, jongle sur le dos, fait des saltos, court partout, tourne après sa queue ; le chien secoue son os, le dragon sa pièce), puis fait une sieste. Il y joue aussi tout seul de temps en temps. « Mon compagnon… » le range (`src/overlay/toy.rs`, réglage `no_toy`).
- Le petit accident de son animal : une fois par jour au plus, deux jours sur cinq environ, il s’accroupit et laisse un caca au pied de l’écran, et Mathéo râle, un petit balai à côté de lui : un clic sur le balai nettoie le plus proche, un clic sur un caca, celui-là ; un seul à la fois. Le dernier parti, il remercie. Sinon il reste là, même après un redémarrage, et ils s’accumulent (10 au plus). Réglage `mess`.
- En appel (Teams, Zoom, Meet… : une appli prend le son d’un micro) : il disparaît de tous les écrans, et revient d’un bond quand tu raccroches, sans rien dire pendant 5 min.
- Attrapé, lancé (physique, rebonds), secoué (6 allers-retours vifs) : muet 6 h.
- Lancé : yeux ronds en vol, écrasé et rebondissant à l’atterrissage, poussière quand il tombe fort ou glisse au sol ; lâché de haut (plus de 260 pt au-dessus du sol), un parachute une fois sur trois.
- En semaine : la pause à 10 h et 16 h, manger à 12 h, rentrer à 18 h (dans la demi-heure, une fois chacune, ses conseils activés et pas muet), réglables dans son menu. Encore au travail (la souris bouge) 10 min après la fin de journée réglée, il râle, puis de plus en plus fort à 30 min, 1 h, 1 h 30 et 2 h (pas si on l’a lancé le soir). Entre ses conseils, toutes les 40 min : yeux, posture, respiration (et l’eau l’été). Lundi matin, la lampe les soirs d’hiver (17 h, novembre à janvier), le week-end, ton retour après 1 h d’absence. Ton prénom, demandé une fois (bulle, puis une petite fenêtre), glissé dans certaines phrases. Rien de tout ça pendant ses 3 premières minutes ; les rappels d’horaire seulement s’il tournait déjà 20 min avant l’heure.
- macOS : posé sur le Dock grâce à l’Accessibilité (demandée au premier lancement, et dans son menu tant qu’elle manque) ; sans elle, juste au-dessus.
- Trois plantes au choix (son menu, « Mon apparence… ») : Mathéo la plante verte, Paloma le cactus, Hélio le tournesol (son cœur tourné vers le pointeur) ; même pot, même visage, et il reste Mathéo (ce ne sont que des noms de skins).
- Clic droit sur lui : son menu, à la première personne (sa version, conseils, se taire, lancer au démarrage, langue, rechercher ou installer une mise à jour, son site, quitter).
- Une seule instance à la fois (port local 47391). Lancé au démarrage dès la première fois (LaunchAgent, clé Run, ~/.config/autostart).

## Mises à jour

Vérifiées au lancement, puis toutes les heures et à la demande (son menu) sur floor. Mathéo l’annonce dans une bulle ; un clic dessus (ou
« Installer la version… » dans son menu) télécharge l’archive, vérifie SHA-256 et signature, remplace
l’appli et la relance.

## Développer

- `cargo run` : le lance, à côté du Mathéo installé (un build de debug a son port, 47392, et ses réglages, `Matheo-dev`).
- `MATHEO_GALLERY=1 cargo run` : tous ses états et ses tenues côte à côte ; `MATHEO_CLOCK=late|friday|10|12|16|17|18|saturday` force l’heure, `MATHEO_CHUTE=1` le parachute à chaque chute, `MATHEO_CARE=1` ses soins toutes les 20 s ; son menu a une page « Démo… » qui joue chaque animation et chaque phrase, `MATHEO_SEASON=christmas|newyear|valentine|easter|halloween` la tenue, `MATHEO_GIFT=1` le cadeau de Noël n’importe quel jour (builds de debug seulement).
- `cargo test`, `cargo clippy`.
- Le test sur un bureau Windows et Linux : `gh workflow run smoke.yml` (`scripts/smoke/`) ; il démarre Mathéo, le survole, le lance, ouvre son menu, et garde des captures et son journal dans les artefacts du run (un seul écran, pas de vraie carte graphique).
- Son journal : `matheo.log` dans le dossier de config (aussi dans son menu, « Mon journal »), refait à chaque lancement.
- L’icône : `scripts/make-icon.py` (Pillow) écrit `assets/icon.png`, `Matheo.icns`, `matheo.ico`.
- Le code : `src/overlay.rs` (lui, ses fenêtres, son menu, ses soins, ses tenues, ses plantes, ses animations), `src/overlay/pet.rs` (son cadeau de Noël et l’animal), `src/i18n.rs` (ses phrases), `src/call.rs` (en appel ou non), `src/update.rs` (ses mises à jour).

## Publier

1. Une section `## [X.Y.Z] - date` dans `CHANGELOG.md`.
2. `scripts/release.sh X.Y.Z` : version, commit, tag, push. La CI (`.github/workflows/release.yml`) compile les trois
   systèmes et publie sur floor (secrets du dépôt : `MATHEO_UPDATE_KEY`, `FLOOR_PUBLISH_TOKEN`,
   `MACOS_SIGN_P12`, `MACOS_SIGN_P12_PASSWORD`).
   Chaque système est publié dès qu’il est prêt, sans attendre les autres (`release-os.yml`) ; en attendant le
   sien, la page propose la version d’avant. Un système en échec : `gh run rerun <run> --failed`.
   En avant-première : `scripts/release.sh X.Y.Z-alpha.N` (sans section dans `CHANGELOG.md`). C’est une appli à
   part, « Mathéo Alpha », installée à côté de la sienne sans y toucher (son dossier `Matheo-alpha`, son démarrage), « dev »
   écrit sur son pot ; chacune ne reçoit que ses propres mises à jour. L’alpha validée, on publie `X.Y.Z` pour tout le monde.
3. Dépôt public : les minutes GitHub Actions sont gratuites.
4. Changer de clé de release : l’ancienne dans le secret `MATHEO_PREVIOUS_KEY` signe encore une version (la
   première qui porte la nouvelle clé publique), puis on supprime ce secret. Les versions plus anciennes
   qui la manquent se réinstallent à la main.
