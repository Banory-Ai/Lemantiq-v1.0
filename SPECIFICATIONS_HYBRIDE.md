# Spécifications Techniques : Architecture Hybride Lemantiq v1.0

Ce document détaille l'implémentation de l'architecture de recherche hybride utilisée dans Lemantiq, conçue pour maximiser la pertinence sémantique tout en garantissant la précision lexicale sur les termes hors-vocabulaire (OOV).

## 1. Philosophie de Conception : "Semantic First"

Contrairement aux approches hybrides classiques qui utilisent la fusion RRF (Reciprocal Rank Fusion) ou la pondération linéaire des scores, Lemantiq adopte une approche de **Query Routing asymétrique**.

### Pourquoi refuser le RRF / Fusion de scores ?
*   **Pollution de l'échelle** : Additionner une distance vectorielle (ex: 1.2) avec un booléen lexical (0 ou 1) détruit la linéarité du modèle de langage.
*   **Inversion de pertinence** : Un mot commun (ex: "jaune") présent dans un document non pertinent peut, via le boost lexical, écraser un document sémantiquement parfait (ex: "banane") qui ne contient pas le mot exact.

---

## 2. Le Pipeline de Recherche (Workflow)

La fonction `search_hybrid` exécute les étapes suivantes de manière séquentielle et isolée :

### Étape A : Bypass Lexical Strict (The Sniper)
1.  **Extraction** : Si la requête contient plus de 3 caractères, elle est envoyée au moteur SQL (LanceDB) via une clause `LIKE`.
2.  **Filtrage** : On ne retient que les documents contenant la phrase ou le mot exact (insensible à la casse).
3.  **Marquage d'Exception** : Ces résultats reçoivent un score spécial de `-1.0`. Ils sont "épinglés" en haut de la pile de résultats.
4.  **Dé-doublonnage** : Ces documents sont ajoutés à un `HashSet` pour éviter d'apparaître deux fois lors de l'étape sémantique.

### Étape B : Recherche Sémantique Immaculée (The Radar)
1.  **Vectorisation** : La requête est transformée en vecteur 384-d via `multilingual-e5-small`.
2.  **Top-K** : Une recherche de voisinage le plus proche (Distance L2) est effectuée dans l'index vectoriel.
3.  **Préservation des scores** : Les distances brutes de LanceDB sont conservées telles quelles, garantissant que l'IA décide seule de l'ordre de pertinence interne.

### Étape C : Normalisation Cosmétique (UI Mapping)
Pour éviter que l'interface n'affiche `0.00%` en raison de distances Euclidiennes dépassant `1.0`, un re-mapping dynamique est appliqué sur le lot final :
*   Le meilleur résultat sémantique est mappé à une distance de `0.05` (**95%** en UI).
*   Le moins bon du Top-K est mappé à `0.60` (**40%** en UI).
*   Ce scaling préserve strictement les écarts relatifs calculés par l'IA tout en rendant le score lisible pour l'humain.

---

## 3. Rendu et Affichage (GUI)

L'interface Slint interprète les scores reçus :
*   **Si score == -1.0** : Affiche le badge **`✓ Lexical Exact`**. Aucune barre de pourcentage n'est affichée pour ne pas induire l'utilisateur en erreur sur une "certitude mathématique" artificielle.
*   **Si score >= 0.0** : Affiche le pourcentage calculé par `(1.0 - score) * 100`.

---

## 4. Spécifications du "Sanitizer" de Snippets

Pour garantir la lisibilité des documents techniques (Excel, Tableaux PDF), Lemantiq n'utilise pas de troncature de caractères fixe.
*   **Compactage de tableaux** : Les lignes courtes consécutives (listes, colonnes de tableaux) sont fusionnées horizontalement avec des espaces pour éviter les snippets verticaux illisibles.
*   **Nettoyage** : Les sauts de ligne multiples et les espaces redondants sont supprimés avant l'affichage.

---
**Version** : 1.0 (Avril 2026)  
**Modèles** : multilingual-e5-small (ONNX)  
**Moteur de stockage** : LanceDB (Storage ACID)
