# PRD — Trigo Whispr

## Dictée vocale et transcription de réunions, en local

**Version** : 1.0 (application 0.9.10)
**Remplace et étend** : le PRD « Enregistrement de réunions (V1) », qui ne couvrait qu'une fonctionnalité
**Auteur** : Axel Dondin
**Demandeur** : Nicolas Michun, responsable innovation de Trigo

---

## 1. Contexte et problème

Les collaborateurs de Trigo écrivent beaucoup (courriels, rapports, comptes rendus) et passent une grande partie de leur journée en réunion (Teams, Zoom, Webex).

- Les outils de dictée et de transcription du marché envoient l'audio dans le cloud, ou ajoutent un robot dans l'appel. Ce n'est pas acceptable pour des échanges qui portent sur des données de clients.
- Il n'existe pas de moyen simple, **local et privé**, de dicter un texte ou de garder la transcription d'une réunion.

## 2. Objectifs et indicateurs

**Objectifs**

- Dicter dans n'importe quelle application par un raccourci clavier, avec une transcription faite sur le poste.
- Enregistrer et transcrire une réunion sans robot dans l'appel, en distinguant ce que dit l'utilisateur (« Moi ») de ce que disent les autres (« Autres »).
- Transcrire un fichier audio ou vidéo existant.
- Ne rien demander à l'utilisateur à l'installation : les modèles nécessaires se téléchargent seuls.
- Garder l'audio et le texte sur la machine.

**Indicateurs de succès**

| Indicateur | Cible |
| --- | --- |
| Réunions Teams et Zoom de 30 minutes enregistrées et transcrites sur Windows 11 | « Moi / Autres » correct sur plus de 90 % des segments |
| Détection d'une réunion | Proposition affichée moins de 10 s après la prise du micro |
| Fausses détections | Aucune sur une journée hors réunion, dictée comprise |
| Réunion perdue lors d'un arrêt brutal | Aucune |
| Charge pendant la capture | Moins de 5 % de processeur sur une machine récente |

## 3. Utilisateurs et scénarios

Un seul type d'utilisateur : le collaborateur Trigo sur son poste Windows. L'application n'a ni compte ni serveur.

- **S1 — Dictée** : j'appuie sur le raccourci, je parle, le texte s'insère dans l'application active.
- **S2 — Réunion lancée à la main** : je rejoins un Zoom, je clique « Enregistrer la réunion ». Une pastille montre que l'enregistrement est actif. Je l'arrête à la fin.
- **S3 — Réunion détectée** : Teams prend le micro, l'application propose d'enregistrer. Quand Teams relâche le micro, elle propose d'arrêter.
- **S4 — Consultation** : après l'arrêt, la transcription se fait en tâche de fond. Je retrouve la réunion avec son texte horodaté, je peux réécouter, copier, exporter, renommer les intervenants.
- **S5 — Fichier** : je dépose un enregistrement audio ou vidéo et j'obtiens sa transcription.
- **S6 — Dictée pendant une réunion** : la dictée continue de fonctionner pendant un enregistrement.
- **S7 — Arrêt brutal** : si l'application plante pendant une réunion, l'audio déjà capté est récupéré au redémarrage.

## 4. Périmètre

**Dans le périmètre**

- **Windows 10 et 11 (x64)** : plateforme principale, toutes les fonctionnalités.
- **macOS (Apple Silicon)** : plateforme secondaire, avec les limites décrites au chapitre 7.
- Dictée, enregistrement de réunions, transcription de fichiers, détection des intervenants, historique.
- Interface en 26 langues, dont le français et l'anglais.

**Hors périmètre de cette version**

- Linux : le code compile, mais aucun installeur n'est produit et la section Réunions est masquée.
- Transcription en direct pendant la réunion.
- Résumé de réunion, questions-réponses ou modèles de notes par IA.
- Intégration au calendrier (Outlook, Google).
- Distinction fiable de Teams ou Meet ouverts dans un navigateur.
- Partage, synchronisation dans le cloud, enregistrement vidéo ou d'écran.
- Plus de 4 intervenants distingués par réunion.

## 5. Exigences fonctionnelles

État : **Livré** = présent dans `main`. **Partiel** et **À faire** sont précisés.

**Dictée**

| ID | Exigence | État |
| --- | --- | --- |
| DIC-1 | Raccourci global pour dicter (Ctrl+Espace sur Windows) ; trois modes : maintenir, basculer, ou les deux selon la durée d'appui | Livré |
| DIC-2 | Transcription locale et insertion du texte dans l'application active ; plusieurs méthodes de collage | Livré |
| DIC-3 | Annulation par Échap pendant l'enregistrement | Livré |
| DIC-4 | Bandeau d'état à l'écran, avec le texte en direct | Livré |
| DIC-5 | Détection de la voix pour ignorer les silences ; découpage des longues dictées aux pauses | Livré |
| DIC-6 | Mots personnalisés (noms propres, sigles) et suppression des mots de remplissage | Livré |
| DIC-7 | Choix de la langue et traduction vers l'anglais, quand le modèle le permet | Livré |
| DIC-8 | Reformulation du texte dicté par un modèle de langage, sur un second raccourci. Désactivée par défaut | Livré |
| DIC-9 | Icône de la zone de notification : dicter, enregistrer une réunion, transcrire un fichier, copier la dernière transcription | Livré |
| DIC-10 | Commandes en ligne pour piloter l'application depuis un script | Livré |

**Modèles**

| ID | Exigence | État |
| --- | --- | --- |
| MOD-1 | Téléchargement automatique des modèles par défaut au premier lancement, sans question | Livré |
| MOD-2 | Un modèle pour la dictée et un autre pour les réunions et les fichiers, modifiables | Livré |
| MOD-3 | Catalogue de 69 modèles, avec recherche, téléchargement et suppression | Livré |
| MOD-4 | La dictée passe devant les traitements de fond | Livré |
| MOD-5 | Accélération par la carte graphique, avec repli sur le processeur en cas d'échec | Livré |

**Enregistrement de réunions**

| ID | Exigence | État |
| --- | --- | --- |
| REU-1 | Capture en deux pistes alignées, micro et son du système, écrites sur disque au fil de l'eau | Livré |
| REU-2 | Si le son du système est indisponible, l'enregistrement continue en micro seul, avec un avertissement visible | Livré |
| REU-3 | Démarrage et arrêt manuels : zone de notification, raccourci, bouton, ligne de commande | Livré |
| REU-4 | Pastille flottante pendant l'enregistrement : durée, niveaux, avertissements, arrêt | Livré |
| REU-5 | Détection automatique d'une réunion et proposition d'enregistrer ; démarrage et arrêt automatiques en option | Partiel : Windows seulement |
| REU-6 | Liste des applications de visio surveillées, modifiable (Teams, Zoom, Slack, Webex activés par défaut) | Livré |
| REU-7 | Transcription après la réunion, piste par piste, fusionnée dans l'ordre « Moi / Autres », avec suppression de l'écho du micro | Livré |
| REU-8 | Détection des intervenants sur la piste « Autres », jusqu'à 4, renommables | Livré |
| REU-9 | Consultation : liste, recherche, texte horodaté, lecteur des deux pistes, copie, export Markdown, renommage, suppression | Livré |
| REU-10 | Reprise après un arrêt brutal ; mise en veille empêchée pendant l'enregistrement | Livré |
| REU-11 | Durée de conservation de l'audio réglable (30 jours par défaut) ; le texte est conservé | Livré |
| REU-12 | Rappel sur le consentement des participants au premier enregistrement | Livré |

**Transcription de fichiers**

| ID | Exigence | État |
| --- | --- | --- |
| FIC-1 | Import d'un fichier audio ou vidéo par glisser-déposer (wav, mp3, m4a, flac, ogg, mp4, mov, mkv…) | Livré |
| FIC-2 | File de traitement en tâche de fond, annulable, la dictée restant prioritaire | Livré |
| FIC-3 | Détection des intervenants, recherche, relance | Livré |
| FIC-4 | Exports texte, Markdown et sous-titres (SRT) | Livré |

**Historique et réglages**

| ID | Exigence | État |
| --- | --- | --- |
| HIS-1 | Historique des dictées : copier, mettre en favori, retranscrire, réécouter, supprimer | Livré |
| HIS-2 | Durée de conservation réglable | Livré |
| REG-1 | Réglages : micro, sons, sortie audio, démarrage avec la session, thème clair ou sombre, langue | Livré |
| REG-2 | Mode portable : données stockées à côté de l'exécutable | Livré |
| REG-3 | Mises à jour automatiques depuis les versions publiées du projet | Livré |

## 6. Modèles

| Usage | Modèle par défaut | Rôle |
| --- | --- | --- |
| Dictée | Parakeet TDT 0.6B v3 | Rapide, pour les dictées courtes |
| Réunions et fichiers | Whisper Large v3 Turbo | Plus précis, pour les enregistrements longs |
| Intervenants | Sortformer (4 intervenants) | Distingue les voix de la piste « Autres » |

Tous les modèles s'exécutent sur le poste. Un seul modèle de transcription est chargé à la fois.

## 7. Plateformes

| Fonction | Windows 10 / 11 | macOS (Apple Silicon) |
| --- | --- | --- |
| Dictée, fichiers, historique | Oui | Oui |
| Capture du micro | Oui | Oui |
| Capture du son du système | Oui. Sur Windows 11 et les versions récentes de Windows 10, les sons de Trigo Whispr sont exclus | macOS 14.6 ou plus. La piste reste muette si l'application n'a pas une signature stable |
| Détection automatique d'une réunion | Oui | Non |
| Installeur publié | Oui, non signé | Oui, signature locale seulement |

**Écarts par rapport au premier PRD des réunions**

- La capture du son du système sur macOS demande la version 14.6, et non 14.2.
- La détection des intervenants, prévue en version 2, est livrée.
- La détection automatique sur macOS, prévue en version 1, n'est pas faite.

## 8. Confidentialité et flux réseau

L'audio et les transcriptions restent sur le poste. L'application n'envoie aucune statistique d'usage.

| Flux réseau | Quand | Ce qui sort |
| --- | --- | --- |
| Téléchargement des modèles | Premier lancement, ou modèle manquant | Rien de l'utilisateur. Source : Hugging Face, avec un miroir de secours externe |
| Mises à jour | Vérification périodique | Rien de l'utilisateur. Source : versions publiées du dépôt GitHub du projet |
| Reformulation par modèle de langage | Seulement si l'utilisateur l'active et saisit une clé | Le **texte** dicté part chez le fournisseur choisi. Jamais l'audio, jamais les réunions |

La reformulation est la seule entorse possible au « tout local ». Elle est désactivée par défaut. Elle peut aussi pointer vers un modèle installé sur le poste.

## 9. Architecture

| Composant | Technologie |
| --- | --- |
| Application de bureau | Tauri : cœur en Rust, interface en React et TypeScript |
| Transcription | Moteur `transcribe-cpp`, isolé dans un processus séparé |
| Accélération | Vulkan sur Windows, Metal sur macOS |
| Données | Bases locales SQLite (historique, réunions, transcriptions) et fichiers audio WAV |
| Réunion | Un dossier par réunion : deux pistes audio, texte, export Markdown |
| Distribution | Installeurs produits par GitHub Actions, publication manuelle |

## 10. Exigences non fonctionnelles

| Domaine | Exigence |
| --- | --- |
| Confidentialité | Audio et texte sur le poste ; voir chapitre 8 |
| Vie privée | L'utilisateur informe les participants ; un rappel s'affiche au premier enregistrement |
| Performance | La capture ne doit gêner ni la dictée ni l'appel |
| Stockage | Environ 115 Mo par heure et par piste ; nettoyage selon la durée de conservation |
| Robustesse | Audio écrit au fil de l'eau ; reprise au redémarrage |
| Langues | Toutes les chaînes de l'interface sont traduites, 26 langues |
| Qualité | Environ 500 tests automatisés sur le cœur de l'application ; tests de l'interface limités |

## 11. Risques

| Risque | Impact | Parade |
| --- | --- | --- |
| Installeur Windows non signé | Avertissement SmartScreen à l'installation ; frein au déploiement | Obtenir un certificat de signature de code |
| Son du système muet sur macOS | Réunion enregistrée en micro seul | Obtenir un certificat Apple Developer ID ; avertissement déjà affiché |
| Détection Windows fondée sur un mécanisme non documenté par Microsoft | Détection manquée ou fausse après une mise à jour de Windows | Recette sur Windows 10 et 11 ; démarrage manuel toujours disponible |
| Suppression de l'écho imparfaite sans casque | Paroles des autres attribuées à « Moi » | Recommander le casque ; limites connues et documentées dans le code |
| Dépendance à des composants externes | Catalogue de modèles, miroir de téléchargement et bibliothèques audio tenus par des tiers | Suivre leurs évolutions ; héberger les modèles par défaut si besoin |
| Clés de reformulation stockées dans le fichier de réglages | Clé lisible sur le poste | Fonction désactivée par défaut ; à cadrer avant tout usage |

## 12. Questions ouvertes

- Comment l'application sera-t-elle déployée sur les postes Trigo, et qui porte le certificat de signature ?
- La reformulation par modèle de langage est-elle autorisée, et vers quel fournisseur ? Faut-il la retirer de la version Trigo ?
- Le rappel de consentement suffit-il au regard des règles internes et du droit applicable ?
- macOS fait-il partie du déploiement, ou reste-t-il un poste de développement ?
- Faut-il héberger les modèles sur une infrastructure Trigo, pour ne pas dépendre de Hugging Face ?
- La durée de conservation par défaut de l'audio (30 jours) convient-elle ?
