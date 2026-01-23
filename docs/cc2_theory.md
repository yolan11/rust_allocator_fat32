# CC2 : Slab Allocator - Théorie

## 1. Introduction

Dans le cadre du cc2, j'ai étudié le fonctionnement d'un slab allocateur, une stratégie de gestion mémoire qui pré-découpe la mémoire en caches de tailles fixes. Celui-ci optimise les allocations d'objets de tailles prévisibles.

Il existe cependant différents types d'allocateurs mémmoire :

- Bump (CC1) (Pointeur qui avance | O(1), simple | Pas de libération individuelle)
- Free List (Liste de blocs libres | Libération possible | Fragmentation, O(n))
- Slab (CC2) (Caches de tailles fixes | O(1) alloc/dealloc, peu de fragmentation | Gaspillage interne)

## 2. Architecture d'un Slab Allocator

### 2.1 Concept de Cache

Un cache permet de gérer un ensemble de blocs de même taille.

SlabAllocator
├── Cache 16 bytes   : [bloc][bloc][bloc][bloc][bloc]
├── Cache 64 bytes   : [bloc][bloc][bloc]
├── Cache 256 bytes  : [bloc][bloc]
└── Cache 1024 bytes : [bloc]

### 2.2 Free List intégrée

Astuce clé : La liste des blocs libres est stockée dans les blocs eux-mêmes.

Avantages :
- Pas de mémoire supplémentaire nécessaire
- Quand un bloc est occupé, l'utilisateur écrase le pointeur (pas grave)
- Quand libéré, on réutilise le début du bloc

## 3. Algorithmes

### 3.1 Allocation

1. Trouver le cache avec la plus petite taille ≥ demandée
2. Vérifier que block_size ≥ alignement requis
3. Si free_list vide → Retourner null (échec)
4. Sinon :
   a. Prendre le head de la free_list
   b. Lire le pointeur "next" stocké dans le bloc
   c. Mettre à jour free_list = next
   d. Retourner le pointeur

Complexité : O(1) (temps constant)

### 3.2 Désallocation

1. Trouver le cache correspondant à la taille
2. Stocker l'ancien head dans le bloc libéré
3. Faire pointer free_list sur ce bloc
4. Décrémenter le compteur used_blocks

Complexité : O(1) (temps constant)

## 4. Gestion de l'unsafe

### 4.1 Pourquoi unsafe est nécessaire

Un allocateur manipule des raw pointers (`*mut u8`), ce qui nécessite :
1. Déréférencement de pointeurs bruts : `*ptr`
2. Casts de types : `ptr as *mut *mut u8`
3. Accès direct à la mémoire

### 4.2 Invariants de sécurité

Pour garantir la sûreté, on doit respecter :
- Jamais déréférencer un pointeur null
- Respecter l'alignement mémoire
- La mémoire doit être valide (pas libérée ailleurs)
- Pas de double-free

## 5. Choix de conception pour CC2

### 5.1 Tailles de caches

Pour un MVP, 4 tailles suffisent :

const SLAB_SIZES: [usize; 4] = [16, 64, 256, 1024];

Justification :
- 6 bytes : Petites structures (tuples, petits vecteurs)
- 64 bytes : Strings courtes, structures moyennes
- 256 bytes : Buffers, vecteurs de taille moyenne
- 1024 bytes : Gros objets, buffers de lecture

### 5.2 Gestion des échecs

Si aucune taille ne convient (ex: allocation de 2000 bytes), l'allocateur retourne null_mut(). L'appelant doit gérer l'erreur.

### 5.3 Alignement

Chaque cache doit respecter :
block_size >= max(requested_size, requested_align)

## 6. améliorations possibles

- Statistiques (taux d'utilisation, gaspillage)
- Support de `GlobalAlloc` (allocateur global Rust)
- Allocations > 1024 bytes (fallback vers un autre allocateur)
- Caches par thread (pour le multithreading)

## 7. Conclusion

Le slab allocator offre un excellent compromis pour les allocations fréquentes d'objets de tailles prévisibles. Sa complexité O(1) et sa faible fragmentation en font un choix idéal pour les systèmes embarqués et les noyaux.

**Prochaines étapes** :
1. Implémenter `SlabCache` (un cache unique)
2. Implémenter `SlabAllocator` (gestionnaire de caches)
3. Écrire les tests unitaires
4. Intégrer dans le projet CC1