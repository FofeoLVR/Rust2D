# Rust2D

Rust2D est un moteur 2D expérimental écrit en Rust. Il utilise SDL2 pour la gestion
de la fenêtre et des événements, ainsi qu'OpenGL 3.3 Core pour le rendu.

Le projet affiche actuellement un carré tournant, composé de deux triangles colorés.
Il possède une boucle de moteur, un système de transformation 2D et des bases pour les
objets, les composants et les scènes.

## Fonctionnalités

- Fenêtre SDL2 redimensionnable
- Contexte OpenGL 3.3 Core
- Chargement, compilation et liaison de shaders GLSL
- Rendu de primitives avec couleurs interpolées par sommet
- Activation du mélange alpha
- Transformation 2D composée de translation, rotation et mise à l'échelle
- Activation et désactivation du VSync
- Mises à jour indépendantes du taux de rafraîchissement grâce au temps écoulé
- Structures préparatoires pour les objets de jeu, les composants, les scènes et les maillages

## Prérequis

- Rust récent, compatible avec l'édition 2024
- Un pilote graphique prenant en charge OpenGL 3.3
- Sur Windows, Visual Studio Build Tools avec les composants C++ peut être nécessaire
  lors de la compilation des dépendances natives

La dépendance SDL2 est regroupée avec `bundled`, aucune installation séparée de
SDL2 ne devrait donc être nécessaire.

## Installation

Cloner le dépôt puis lancer le projet depuis sa racine :

```bash
git clone https://github.com/FofeoLVR/Rust2D.git
cd Rust2D
cargo run
```

Pour compiler une version optimisée :

```bash
cargo build --release
```

L'exécutable sera alors disponible dans `target/release/`.

## Contrôles

| Touche | Action |
| --- | --- |
| `F` | Activer ou désactiver le VSync |
| `Alt + F4` / fermeture de la fenêtre | Quitter l'application |

## Structure du projet

```text
src/
├── main.rs                      Point d'entrée et boucle principale
├── engine/
│   ├── engine.rs                Boucle du moteur, événements et mises à jour
│   └── render/
│       ├── renderer.rs          VBO, VAO et rendu du maillage
│       ├── shader.rs            Chargement, compilation et liaison
│       └── shaders/
│           ├── basic.vert       Shader de sommet
│           └── basic.frag       Shader de fragment
│   ├── objects/
│   │   ├── object.rs            Objet de jeu
│   │   ├── mesh.rs              Représentation de maillage
│   │   ├── component.rs         Énumération des composants
│   │   └── components/
│   │       ├── MeshRenderer.rs  Composant de rendu de maillage
│   │       └── rigidbody.rs     Composant de physique
│   └── scene/
│       └── scene.rs             Conteneur de scènes
└── math/
    ├── vec2.rs                  Vecteur 2D
    ├── mat3.rs                  Matrice 3 x 3
    └── transform.rs             Position, rotation et échelle
```
