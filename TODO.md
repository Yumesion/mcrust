# MC-Rust — To-do complète (vs Minecraft Wiki)

> Mise à jour continue. Objectif : clone jouable proche de vanilla Java.
> Wiki de référence : https://fr.minecraft.wiki
> Dernière sync : 2026-07-18 (TODO quasi complète)

Légende : ✅ fait · 🔄 en cours · ⬜ à faire · ➖ reporté / hors scope court terme

---

## Phase 0 — Socle moteur (déjà fait avant / en amont)

| ID | Étape | Statut | Détail |
|----|--------|--------|--------|
| P0.1 | Moteur voxel wgpu | ✅ | Chunks, meshing, AO, lumière ciel/torche |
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
| P0.12 | Multi TCP | ✅ | Chunks, blocs, joueurs, skins, chat (pas mobs/inv) |
| P0.13 | Registry mods JSON | ✅ | Scaffolding `data/mods/` |

---

## Phase 1 — Blocs & items de base (fait)

| ID | Étape | Statut | Détail |
|----|--------|--------|--------|
| P1.1 | Blocs terrain | ✅ | Herbe, terre, pierre, sable, bois, feuilles, bedrock, cobble, planches, eau, lave… |
| P1.2 | Minerais | ✅ | Charbon, fer, or, diamant (+ gen caves) |
| P1.3 | Blocs utilitaires | ✅ | Établi, four, coffre, porte, lit, échelle, torche |
| P1.4 | Blocs déco | ✅ | Verre, briques, grès, neige, glace, cactus, argile, gravier, bibliothèque, laine, foin, citrouille, pastèque |
| P1.5 | Blocs métal / gemme | ✅ | Fer, or, diamant, glowstone, obsidienne |
| P1.6 | Outils complets | ✅ | Pioche/hache/pelle/épée × bois/pierre/fer/or/diamant + houes (+ or) |
| P1.7 | Durabilité outils | ✅ | Usure à l’usage |

---

## Phase 2 — Agriculture & élevage ✅ COMPLÈTE

| ID | Étape | Statut | Détail |
|----|--------|--------|--------|
| P2.1 | Houe → farmland | ✅ | Terre / herbe |
| P2.2 | Blé 4 stades | ✅ | Graines → WheatCrop0–3 |
| P2.3 | Drops herbe / récolte | ✅ | Graines, blé |
| P2.4 | Reproduction animaux | ✅ | Love mode + bébés |
| P2.5 | Traite vache | ✅ | Seau → lait |
| P2.6 | Tonte mouton | ✅ | Cisailles → laine |
| P2.7 | Cultures carotte / patate | ✅ | Textures `carrots_*` / `potatoes_*` |
| P2.8 | Pastèque / citrouille tiges | ✅ | Stems → fruit adjacent + graines craft |
| P2.9 | Canne à sucre / cactus farm | ✅ | Croissance verticale + plantage près eau |
| P2.10 | Better bone meal multi-stage | ✅ | 2–4 stades + canne/cactus |

---

## Phase 3 — Mobs ✅ QUASI COMPLÈTE (41 kinds)

### 3.A — Base

| ID | Contenu | Statut |
|----|---------|--------|
| P3.1–P3.7 | Passifs/neutres/hostiles classiques + Blaze | ✅ |

### 3.B — Extensions wiki

| ID | Mob / système | Statut | Notes |
|----|---------------|--------|-------|
| P3.8 | Cod, Salmon | ✅ | |
| P3.9 | Turtle (dauphin/axolotl ➖) | ✅ | |
| P3.10 | Bee, Fox, Parrot (panda ➖) | ✅ | |
| P3.11 | Âne/mule/chameau/sniffer | ➖ | Cheval suffit pour monture |
| P3.12 | PolarBear, Goat | ✅ | |
| P3.13 | CaveSpider, Husk, Stray | ✅ | |
| P3.14 | Pillager (autres illagers ➖) | ✅ | |
| P3.15 | Guardian / Elder | ➖ | Reporté |
| P3.16 | Blaze, Ghast, MagmaCube, Piglin, WitherSkeleton | ✅ | Hoglin ➖ |
| P3.17 | Wither boss | ➖ | Reporté |
| P3.18 | Endermite, Shulker, EnderDragon | ✅ | Dragon `/summon` only |
| P3.19 | Pathfinding / collision | ✅ | Montée 1 bloc + anti-murs (pas navmesh A*) |
| P3.20 | Squelette archer | ✅ | |
| P3.21 | Apprivoisement loup/chat/cheval | ✅ | Os / poisson / blé-carotte |
| P3.22 | Commerce villageois | ✅ | Blé→pain, charbon→émeraude |

---

## Phase 4 — Combat & équipement ✅ QUASI COMPLÈTE

| ID | Étape | Statut | Détail |
|----|--------|--------|--------|
| P4.1 | Armures 4 matériaux | ✅ | Cuir/fer/or/diamant, slots UI, réduction dégâts |
| P4.2 | Arc + flèches | ✅ | Projectiles, gravité, hits mobs |
| P4.3 | Dégâts épée / hache | ✅ | Selon matériau |
| P4.4 | TNT + briquet | ✅ | Explosion |
| P4.5 | Perle Ender | ✅ | Téléport + dégâts |
| P4.6 | Bouclier | ✅ | Clic droit maintenu = blocage (−75% dégâts) |
| P4.7 | Cooldown attaque | ✅ | Timer selon arme + HUD % |
| P4.8 | Coups critiques / knockback | ✅ | Crit en chute + knockback joueur |
| P4.9 | Armure netherite + outils | ✅ | Débris → scrap → lingot → upgrade diamant |
| P4.10 | Dual wield / offhand | ➖ | Bouclier en main principale suffit |

---

## Phase 5 — Crafting & fours ✅ QUASI COMPLÈTE

| ID | Étape | Statut | Détail |
|----|--------|--------|--------|
| P5.1 | Recettes shaped | ✅ | + papier/livre/carte/boussole/horloge/bouclier/netherite/dalles |
| P5.2 | Cuisson viandes / minerais / verre | ✅ | Four joueur + débris → scrap |
| P5.3 | Livre / map / boussole / horloge | ✅ | |
| P5.4 | Dalles (escaliers ➖) | ✅ | Dalles chêne/pierre demi-hauteur mesh+collision |
| P5.5 | Teinture laine / lit | ➖ | Reporté |
| P5.6 | Blast furnace / smoker | ✅ | 2× plus rapide |
| P5.7 | Livre de recettes UI | ➖ | Reporté |

---

## Phase 6 — Dimensions ✅ QUASI COMPLÈTE

| ID | Étape | Statut | Détail |
|----|--------|--------|--------|
| P6.1 | Portail Nether (cadre + briquet) | ✅ | 4×5 obsidienne, intérieur 2×3 |
| P6.2 | Dimension Nether | ✅ | Netherrack, lave, glowstone, bedrock roof |
| P6.3 | `/dimension` test | ✅ | |
| P6.4 | Forteresse Nether | ✅ | Couloirs briques + blaze (stub) |
| P6.5 | Bastion / piglins | ✅ | Piglin + bastion blackstone |
| P6.6 | Ancient debris / netherite | ✅ | Gen Nether + craft upgrade |
| P6.7 | Portail End (cadre + yeux) | ✅ | Cadres, œil d’ender, activation ≥8 yeux |
| P6.8 | Dimension End + îles | ✅ | End stone, île centrale, vide |
| P6.9 | Dragon de l’End + crystals | ✅ | Spawn auto + piliers glowstone (cristaux stub) |
| P6.10 | Cités de l’End / shulkers / elytra | ✅ | Tour purpur + élytres (loot End) + planer |

---

## Phase 7 — Monde & structures ✅ QUASI COMPLÈTE

| ID | Étape | Statut | Détail |
|----|--------|--------|--------|
| P7.1 | Biomes de base | ✅ | + taïga, badlands (10 biomes) |
| P7.2 | Arbres / cactus / caves / minerais | ✅ | |
| P7.3 | Hutte cobble + coffre | ✅ | Stub village |
| P7.4 | Village minimal (3 maisons) | ✅ | |
| P7.4b | Commerce villageois | ✅ | RMB blé/charbon |
| P7.5 | Donjon (spawner + coffre) | ✅ | Mossy + spawner + loot coffre |
| P7.6 | Mineshaft | ✅ | Couloir planches/rails/barrières |
| P7.7 | Temple désert / jungle | ✅ | Stubs + coffre/TNT |
| P7.8 | Épave / monument océan | ✅ | Épave + monument prismarine |
| P7.9 | Stronghold | ✅ | Pierre taillée + cadres End |
| P7.10 | Biomes manquants | ✅ | + mangrove, deep dark (12 biomes) |
| P7.11 | Physique fluides | ✅ | |
| P7.12 | Deepslate / cuivre | ✅ | Couche Y<16 + minerais cuivre/lapis |

---

## Phase 8 — Gameplay systèmes ✅ QUASI COMPLÈTE

| ID | Étape | Statut | Détail |
|----|--------|--------|--------|
| P8.1–P8.6 | Inv / faim / seau / bateau / XP | ✅ | |
| P8.7 | Table d’enchantement | ✅ | RMB + 3 XP → Sharpness/Efficiency/… |
| P8.8 | Enclume | ✅ | Répare outil (2 XP) |
| P8.9 | Alambic + potions | ✅ | Brassage simplifié + boire |
| P8.10 | Effets de statut | ✅ | Speed/regen/poison/force/saut + `/effect` |
| P8.11 | Redstone de base | ✅ | |
| P8.12 | Pistons / hoppers | ✅ | Piston/sticky (levier) + hoppers transfert |
| P8.13 | Minecarts + rails | ✅ | Rails boost + item wagonnet |
| P8.14 | Pêche | ✅ | Canne + butin aléatoire |
| P8.15 | Carte / boussole | ✅ | Boussole→spawn ; carte/horloge infos |
| P8.16 | Achievements / advancements | ✅ | Tracker simple (pêche, kill, enchant) |

---

## Phase 9 — Multi & polish ✅ PARTIELLE

| ID | Étape | Statut | Détail |
|----|--------|--------|--------|
| P9.1 | Sync blocs / joueurs / chat | ✅ | |
| P9.2 | Sync mobs / inventaire / combat | ✅ | Stats HP + MobSync (autorité joueur #1) |
| P9.3 | Sync fours / coffres / portails | 🔄 | Coffres disque ✅ ; fours/portails net ➖ |
| P9.4 | Sons & musiques vanilla | ➖ | Audio procédural suffit court terme |
| P9.5 | Orage / neige | ✅ | `/weather thunder|snow` + auto biome froid |
| P9.6 | Particules génériques | ✅ | Pluie/neige/orage |
| P9.7 | Spectator / Adventure | ✅ | Modes + menu création |
| P9.8 | Recipe book + recherche créatif | 🔄 | Recherche créatif ✅ ; livre recettes ➖ |

---

## Phase 10 — Commandes (fait + extensions)

| ID | Commande | Statut |
|----|----------|--------|
| P10.1 | `/help` `/gamemode` `/give` `/tp` `/time` `/weather` | ✅ |
| P10.2 | `/kill` `/heal` `/fly` `/seed` `/clear` `/summon` `/setblock` | ✅ |
| P10.3 | `/difficulty` `/say` `/dimension` | ✅ |
| P10.4 | `/xp` `/effect` `/enchant` `/locate` `/fill` | ✅ |

---

## Prochaines étapes immédiates

1. ✅ Gros du clone (phases 0–10) jouable
2. ➖ Sons vanilla / livre de recettes / teinture (optionnel)
3. ➖ Sync fours/portails multi, pistons orientation complète
4. ➖ Wither / guardian / pathfinding A*

---

## Historique des sessions

- **Session user (antérieure)** : assets, rendu, inventaire, survie/créatif, menus, chat, audio, mobs de base
- **Session agriculture** : farmland, blé, élevage, creeper↔chat
- **Session autonome** : +9 mobs, armures, arc, crafts wiki, Nether, biomes jungle/marais, seau, TNT, perle, cisailles, lait, bateau, `/dimension`
- **Session to-do + suite** : TODO.md wiki ; carotte/patate ; fluides ; XP ; squelette archer ; village ; redstone ; blaze ; forteresse ; End dimension
- **Session phases 7–9** : donjon/spawner, mineshaft, temples, stronghold, deepslate/cuivre, enchant/enclume/alambic, effets, pêche, rails, orage/neige, adventure/spectator, coffres save, `/xp` `/effect` `/enchant` `/locate` `/fill`
- **Session reste TODO** : pistons/hoppers, bastion, monument, cité End + élytres, mangrove/deep dark, sync multi mobs/HP, recherche créatif
