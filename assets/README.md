# Assets

Place les textures Minecraft ici :

```
assets/minecraft/textures/block/...
assets/minecraft/textures/gui/...
```

## Extraction automatique

Depuis la racine du projet (Minecraft / PrismLauncher installé) :

```bash
chmod +x scripts/extract_mc_assets.sh
./scripts/extract_mc_assets.sh
```

Ou avec un jar précis :

```bash
MC_JAR=/chemin/vers/minecraft-1.21.1-client.jar ./scripts/extract_mc_assets.sh
```

## Partage du projet

- Le **code** se partage librement (MIT).
- Les **textures Mojang** sont protégées : chaque personne extrait depuis **sa** copie de Minecraft.
- Ne commit / ne publie pas `assets/minecraft/` sur un dépôt public.
