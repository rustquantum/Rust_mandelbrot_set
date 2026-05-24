# 🚀 Mandelbrot_set

[![Rust Version](https://shields.io)](https://rust-lang.org)

Ce logiciel vous permet d'imprimer la fractale de l'ensemble de mandelbrot dans fichier png
## ✨ Fonctionnalités

- **Rapidité :** Écrit en Rust pour des performances maximales.
- **Sécurité :** Zéro crash grâce à la gestion stricte de la mémoire de Rust.
- **Léger :** Aucune dépendance lourde, binaire autonome.
## 📦 Installation

### Prérequis

Vous devez installer l'outil de gestion de paquets Rust **Cargo**.
```bash
curl --proto '=https' --tlsv1.2 -sSf https://rustup.rs | sh
```

### Depuis les sources

```bash
# Cloner le dépôt
git clone https://github.com/rustquantum/Rust_mandelbrot_set.git

# Accéder au dossier
cd mandelbrot_set

# Compiler en mode release
cargo build --release
```
Le fichier exécutable se trouvera dans le dossier `./target/release/`.

## 🚀 Utilisation

Voici comment lancer le logiciel rapidement :

```bash
./target/release/mandelbrot_set filename.png 1000x1000 -2.1,1.2 0.6,-1.2
```

### Exemples de commandes

```bash
# Exemple 1 : Aide
mandelbrot_set --help

# Exemple 2 : Version
nom_du_logiciel --version
```

## 🧪 Tests

Pour exécuter la suite de tests unitaires :

```bash
cargo test
```

## 🤝 Contribution

Les contributions sont les bienvenues ! 
1. Forkez le projet.
2. Créez votre branche (`git checkout -b feature/SuperFeature`).
3. Commitez vos changements (`git commit -m 'Ajout de SuperFeature'`).
4. Pushez la branche (`git push origin feature/SuperFeature`).
5. Ouvrez une Pull Request.
