# 4 · Colecciones: Vec, String, HashMap

[Índice](../README.md) · ← [3 · Structs y enums](03-structs-enums.md) · Siguiente → [5 · Errores](05-errores.md)

> ▶️ `cargo run --example 04_colecciones` · 📄 [`examples/04_colecciones.rs`](../examples/04_colecciones.rs)
> ➕ Capítulo añadido como referencia rápida.

## `Vec<T>`

| Operación | Código | Nota |
|---|---|---|
| Crear | `Vec::new()`, `vec![1, 2, 3]`, `vec![0; 10]` | |
| Añadir / quitar | `push(x)`, `pop()` → `Option<T>` | |
| Leer | `v[i]` 💥 si no existe · `v.get(i)` → `Option<&T>` | prefiere `get` si dudas |
| Recorrer | `for x in &v`, `for x in &mut v`, `for x in v` | ver capítulo 10 |
| Útiles | `len`, `is_empty`, `contains`, `sort`, `dedup`, `retain`, `extend` | |

¿Elementos de tipos distintos? Usa un `enum` (ver `Celda` en el ejemplo) o
`Vec<Box<dyn Trait>>` (capítulo 7).

## `String`

```rust
let mut s = String::from("Hola");
s.push(',');                 // un char
s.push_str(" mundo");        // un &str
let t = s.clone() + "!";     // `+` consume el de la izquierda
let u = format!("{s} {t}");  // no consume nada: la forma más cómoda
```

⚠️ **No se puede** hacer `s[0]`: los `String` son UTF-8 y un carácter ocupa de
1 a 4 bytes. Usa:

- `s.chars()` → caracteres
- `s.bytes()` → bytes
- `s.chars().nth(0)` → `Option<char>`

Métodos frecuentes: `trim`, `split`, `split_whitespace`, `lines`, `to_uppercase`,
`replace`, `starts_with`, `contains`, `parse::<T>()`.

## `HashMap<K, V>`

```rust
use std::collections::HashMap;

let mut stock = HashMap::new();
stock.insert("manzana", 5);
stock.get("manzana");                     // Option<&V>
*stock.entry("pera").or_insert(0) += 1;   // insertar-o-modificar
stock.remove("manzana");
```

La **entry API** es el patrón idiomático para contadores y agrupaciones:

```rust
for palabra in texto.split_whitespace() {
    *mapa.entry(palabra).or_insert(0) += 1;
}
```

⚠️ El orden de iteración de un `HashMap` **no está garantizado**. Si lo
necesitas ordenado, usa `BTreeMap` u ordena las claves.

## Otras colecciones de `std::collections`

| Tipo | Úsalo para |
|---|---|
| `HashSet<T>` | valores únicos, pertenencia rápida |
| `BTreeMap` / `BTreeSet` | como los anteriores pero **ordenados** |
| `VecDeque<T>` | cola: insertar/quitar por ambos extremos |
| `BinaryHeap<T>` | cola de prioridad |

## Ejercicios

1. Dado un `Vec<i32>`, devuelve la mediana y la moda (usa `sort` y un `HashMap`).
2. Convierte frases a "pig latin" (`primera → rimera-pay`, `manzana → anzana-may`)
   cuidando los caracteres UTF-8.
3. Agrupa `vec![("ana", "ventas"), ("luis", "it"), ("eva", "ventas")]` en
   `HashMap<&str, Vec<&str>>` por departamento con `entry().or_default()`.
