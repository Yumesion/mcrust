# MC-Rust

Clone **Minecraft-like** performant écrit en **Rust**, jouable nativement sur **Fedora/Linux** et **Windows**.

> **v1.x** — Menu principal, survie/créatif, chat + commandes, biomes, multi, jour/nuit, mobs

## Fonctionnalités

- **Menu** : mondes solo (créer/jouer/supprimer), multi, paramètres (skin / touches)
- **Survie & Créatif** (palette de tous les blocs en créatif)
- **Chat** (T) + **commandes** (/give, /tp, /time, /gamemode…) + menu F1
- Monde voxel + AO, lumière, jour/nuit, pluie, coffres/portes/lits, mobs/zombies
- Multi TCP, skins, registry mods JSON

## Prérequis

### Fedora / Linux
```bash
sudo dnf install rust cargo mesa-vulkan-drivers vulkan-loader-devel unzip
# ou rustup :
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Windows
- [Rust](https://rustup.rs/) (stable)
- Pilotes GPU à jour (Vulkan ou DirectX 12)

## Textures Minecraft (partage)

Le jeu charge d’abord `assets/minecraft/`. Chaque personne extrait depuis **sa** install Minecraft :

```bash
chmod +x scripts/extract_mc_assets.sh
./scripts/extract_mc_assets.sh
```

Sinon le jeu lit le jar PrismLauncher / `.minecraft`, puis un fallback procédural.

> Les assets Mojang ne doivent **pas** être publiés sur un dépôt public (voir `assets/README.md`).

## Lancer

```bash
cd "MC rust"
./scripts/extract_mc_assets.sh   # une fois
cargo run --release
```

Nouveau monde recommandé après mise à jour du terrain (anciennes saves peuvent garder des trous de grottes).
Serveur multi :
```bash
cargo run --release --bin mc-rust-server -- --bind 0.0.0.0:25566 --seed 42021
```

Client multi :
```bash
cargo run --release -- --connect 127.0.0.1:25566
```

## Contrôles

| Touche | Action |
|--------|--------|
| ZQSD / WASD | Se déplacer |
| Souris | Regarder |
| Espace | Sauter |
| Shift | Sprint |
| Ctrl (gauche) | Sneak |
| E | Inventaire |
| T | Chat |
| / | Chat (commande) |
| F1 | Menu commandes (aide + exécution) |
| G | Jeter l'item |
| F | Vol |
| F3 | 1re / 3e personne |
| F5 | Sauvegarder |
| Molette / 1-9 | Hotbar |
| Clic G / D | Miner / Placer |
| Échap | Pause → menu / paramètres |

### Commandes utiles
`/gamemode creative` · `/give torch 64` · `/time set night` · `/weather rain` · `/tp 0 80 0` · `/help`

## Skins

1. **Échap** → Importer un skin `.png` (64×64, 64×32, 128×128)
2. Aperçu + pseudo sauvegardés dans `~/.config/mc-rust/`
3. Visible en 3e personne (F3)

## Mods (Phase 5 — préparation)

Placez des packs JSON dans `data/mods/` :

```json
{
  "meta": { "id": "mon_mod", "name": "Mon Mod", "version": "0.1.0", "description": "..." },
  "items": { "mon_item": 2001 },
  "blocks": { "mon_bloc": 2001 },
  "recipes": []
}
```

Quand tu fournis des jars/sources de mods Java 1.21.1, on porte les features vers ce registre.

## Roadmap

| Phase | Contenu | Statut |
|-------|---------|--------|
| 1 | v1 base (chunks, eau, skins 3D, save) | ✅ |
| 2 | Survival | ✅ |
| 3 | Biomes / grottes / structures / gen async | ✅ |
| 4 | Multijoueur | ✅ |
| 5 | Ports mods Java via registry | 🔲 (infra prête) |

## Licence

MIT — Projet éducatif / fan-made. Minecraft est une marque de Mojang/Microsoft.
