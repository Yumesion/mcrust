# MC-Rust — To-do complète (vs Minecraft Wiki)

> Mise à jour continue. Objectif : clone jouable proche de vanilla Java.
> Wiki de référence : https://fr.minecraft.wiki
> Dernière sync : 2026-07-18 (TODO complète + opts streaming/meshing)

Légende : ✅ fait · 🔄 en cours · ⬜ à faire · ➖ reporté / hors scope court terme

---

## Phase 0 — Socle moteur (déjà fait avant / en amont)

| ID | Étape | Statut | Détail |
|----|--------|--------|--------|
| P0.1 | Moteur voxel wgpu | ✅ | Chunks, meshing, AO, lumière ciel/torche (émetteurs capés) |
| P0.2 | Monde / sauvegarde | ✅ | Création, chargement, suppression mondes |
| P0.3 | Joueur FPS | ✅ | Caméra, collision AABB, sprint, sneak, vol créatif |
| P0.4 | Modes survie / créatif | ✅ | `GameMode`, inventaire créatif |
| P0.5 | Textures MC | ✅ | `assets/minecraft` → jar → procédural |
| P0.6 | Skin joueur | ✅ | Import PNG, 3e personne, sync multi |
| P0.7 | Menus | ✅ | Principal, mondes, multi, settings, pause, aide commandes |
| P0.8 | Chat + commandes | ✅ | Voir Phase 8 |
| P0.9 | Audio procédural | ✅ | Place/break/hurt/swing (pas sons vanilla) |
| P0.10 | Météo pluie | ✅ | `/weather`, particules |
| P0.11 | Jour / nuit | ✅ | Cycle ~10 min, lit → aube |
| P0.12 | Multi TCP | ✅ | Chunks, blocs, joueurs, skins, chat, mobs/HP, fours/dim |
| P0.13 | Registry mods JSON | ✅ | Scaffolding `data/mods/` |

---

## Phase 1 — Blocs & items de base (fait)

| ID | Étape | Statut | Détail |
|----|--------|--------|--------|
| P1.1–P1.7 | Terrain, minerais, outils, durabilité | ✅ | Voir historique |

---

## Phase 2 — Agriculture & élevage ✅ COMPLÈTE

| ID | Étape | Statut |
|----|--------|--------|
| P2.1–P2.10 | Farmland, cultures, élevage, bone meal | ✅ |

---

## Phase 3 — Mobs ✅ COMPLÈTE (~44 kinds)

| ID | Mob / système | Statut | Notes |
|----|---------------|--------|-------|
| P3.1–P3.14 | Passifs / neutres / hostiles classiques | ✅ | |
| P3.15 | Guardian / Elder | ✅ | Monument + `/summon` |
| P3.16 | Blaze, Ghast, MagmaCube, Piglin, WitherSkeleton | ✅ | Blaze forteresse via pending_spawns |
| P3.17 | Wither boss | ✅ | `/summon` + rituel T sable des âmes |
| P3.18 | Endermite, Shulker, EnderDragon | ✅ | Cristaux End soignent le dragon |
| P3.19 | Pathfinding / collision | ✅ | Montée 1 bloc (pas A*) |
| P3.20–P3.22 | Archer, apprivoisement, commerce | ✅ | |
| — | Âne/mule/chameau/sniffer/hoglin/illagers | ➖ | Hors scope |

---

## Phase 4 — Combat & équipement ✅

| ID | Étape | Statut | Détail |
|----|--------|--------|--------|
| P4.1–P4.9 | Armures, arc, netherite, bouclier, crits… | ✅ | |
| P4.10 | Dual wield / offhand | ➖ | Bouclier main principale suffit |

---

## Phase 5 — Crafting & fours ✅

| ID | Étape | Statut | Détail |
|----|--------|--------|--------|
| P5.1–P5.4 | Recettes, cuisson, dalles | ✅ | + escaliers chêne/pierre |
| P5.5 | Teinture laine | ✅ | 6 teintures + laines colorées (RMB dye) |
| P5.6 | Blast furnace / smoker | ✅ | |
| P5.7 | Livre de recettes UI | ✅ | Panneau latéral établi/inv |

---

## Phase 6 — Dimensions ✅

| ID | Étape | Statut | Détail |
|----|--------|--------|--------|
| P6.1–P6.10 | Nether, End, bastion, cité, élytres… | ✅ | Cristaux End réels ; blaze forteresse |

---

## Phase 7 — Monde & structures ✅

| ID | Étape | Statut | Détail |
|----|--------|--------|--------|
| P7.1–P7.12 | Biomes, villages, donjons, temples, stronghold… | ✅ | `/locate` déterministe réel |

---

## Phase 8 — Gameplay systèmes ✅

| ID | Étape | Statut | Détail |
|----|--------|--------|--------|
| P8.1–P8.16 | Inv, XP, enchant, potions, redstone, pistons, hoppers… | ✅ | Pistons orientés au placement |

---

## Phase 9 — Multi & polish ✅

| ID | Étape | Statut | Détail |
|----|--------|--------|--------|
| P9.1 | Sync blocs / joueurs / chat | ✅ | |
| P9.2 | Sync mobs / stats combat | ✅ | MobSync + HP |
| P9.3 | Sync fours / coffres / portails | ✅ | Coffres disque ; FurnaceSync + EnterDimension net |
| P9.4 | Sons & musiques vanilla | ➖ | Audio procédural suffit |
| P9.5–P9.7 | Orage / neige / particules / spectator | ✅ | |
| P9.8 | Recipe book + recherche créatif | ✅ | Les deux |

---

## Phase 10 — Commandes ✅

| ID | Commande | Statut |
|----|----------|--------|
| P10.1–P10.4 | help…fill, locate, summon wither/guardian… | ✅ |

---

## Perf / streaming (2026-07-18)

| Optimisation | Statut |
|--------------|--------|
| Spawn : 5×5 chunks sync, reste async | ✅ |
| Meshing sans régénération voisins | ✅ |
| Lumière locale via liste d'émetteurs (cap) | ✅ |
| rebuild_mesh sans clone de chunk | ✅ |
| Meshes dirty : plus proches d'abord, max 6/frame | ✅ |
| Ingest async max 8 chunks/frame | ✅ |
| `rayon::spawn` pour gen (pas de thread OS/500ms) | ✅ |
| `surface_y_fast` lecture directe chunk | ✅ |
| Hoppers throttle 0.4s, rayon ≤4 | ✅ |
| Fluides rayon 6 + cap 48 updates/tick | ✅ |
| Perlin structure en cache thread-local | ✅ |
| pending_spawns drainés par lots | ✅ |

---

## Prochaines étapes (optionnel / polish)

1. ➖ Sons vanilla (.ogg) / musique
2. ➖ Dual wield, A* pathfinding, plus de teintes lit
3. ➖ Sync inventaire joueur complet en multi

---

## Historique des sessions

- **Sessions antérieures** : socle → agriculture → mobs → dimensions → structures → commandes
- **Session freeze monde** : streaming progressif + fix meshing lumière (minutes → ms)
- **Session TODO final + opts** : teintures, livre recettes, guardian/wither, sync fours/dim, pistons orientés, locate réel, cristaux End, blaze forteresse, 2e passe perf
