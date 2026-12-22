# 3 · Structs, enums y pattern matching

[Índice](../README.md) · ← [2 · Ownership](02-ownership.md) · Siguiente → [4 · Colecciones](04-colecciones.md)

> ▶️ `cargo run --example 03_structs_enums` · 📄 [`examples/03_structs_enums.rs`](../examples/03_structs_enums.rs)
> 📓 De tus notas: el newtype `Porcentaje` ([`src/porcentaje.rs`](../src/porcentaje.rs)) y `struct Ferris;`.

## Structs

```rust
#[derive(Debug, Clone, PartialEq)]
struct Usuario { nombre: String, activo: bool }

impl Usuario {
    fn new(nombre: &str) -> Self { Self { nombre: nombre.into(), activo: true } }
    fn saludo(&self) -> String { format!("Hola, {}", self.nombre) } // lee
    fn desactivar(&mut self) { self.activo = false; }               // modifica
    fn into_nombre(self) -> String { self.nombre }                   // consume
}
```

| Receptor | Significado | Llamada |
|---|---|---|
| (ninguno) | función asociada ("estática") | `Usuario::new(..)` |
| `&self` | solo lectura | `u.saludo()` |
| `&mut self` | modifica | `u.desactivar()` (requiere `let mut u`) |
| `self` | consume el valor | `u.into_nombre()` → `u` ya no existe |

Tres formas de struct:

```rust
struct Usuario { nombre: String }   // con campos con nombre
struct Color(u8, u8, u8);           // tuple struct → c.0, c.1
struct Ferris;                      // unit struct → útil para implementar traits
```

## El patrón *newtype* 📓

Envolver un tipo primitivo para darle **reglas propias**:

```rust
pub struct Porcentaje(u32);   // campo privado

impl Porcentaje {
    pub fn new(valor: u32) -> Porcentaje {
        if valor > 100 { panic!("El porcentaje debe estar entre 0 y 100 …") }
        Porcentaje(valor)
    }
}
```

Como el campo no es `pub`, desde fuera **solo** se puede crear con `new`: es
imposible tener un `Porcentaje(150)`. "Haz que los estados inválidos sean
irrepresentables".

💡 Añadimos `try_new` que devuelve `Result` en vez de entrar en pánico. Regla:
- `panic!` → error del **programador** (un bug).
- `Result` → error **esperable** (entrada del usuario, red, ficheros…).

## `#[derive]`

| Trait | Te da |
|---|---|
| `Debug` | `{:?}` |
| `Clone` / `Copy` | `.clone()` / copia implícita (solo si todos los campos son Copy) |
| `PartialEq` / `Eq` | `==`, `!=` |
| `PartialOrd` / `Ord` | `<`, `>`, ordenar |
| `Hash` | usar como clave de `HashMap` |
| `Default` | `Tipo::default()` con valores "cero" |

## Enums

Cada variante puede llevar datos distintos; eso los hace mucho más potentes que
en otros lenguajes:

```rust
enum Mensaje {
    Salir,
    Mover { x: i32, y: i32 },
    Escribir(String),
}
```

### `match` es exhaustivo

Si añades una variante nueva, el compilador marca **todos** los `match` que no
la cubren. Es una de las mayores ventajas de Rust al refactorizar.

### Patrones útiles

```rust
match punto {
    (0, 0) => …,
    (x, 0) | (0, x) => …,          // alternativas
    (x, y) if x == -y => …,        // guarda
    _ => …,
}
match edad { n @ 0..=17 => …, n => … }        // ligar con @
let Usuario { nombre, .. } = u;               // desestructurar
```

## `Option<T>`: no hay `null`

```rust
enum Option<T> { Some(T), None }
```

```rust
if let Some(n) = lista.first() { … }          // un solo caso
let Some(n) = lista.first() else { return };  // extraer o salir
```

El compilador **te obliga** a manejar el caso `None`. Más métodos en el capítulo 5.

## Ejercicios

1. Crea `enum Moneda { Peso, Dolar, Euro }` y `fn a_pesos(m: Moneda, cantidad: f64) -> f64`.
2. Añade una variante `Mensaje::Pegar { texto: String, veces: u8 }` y observa
   cómo el compilador te señala el `match` incompleto.
3. Crea un newtype `Email(String)` con `try_new` que exija una `@`.
4. Implementa `Rectangulo::cuadrado(lado: f64) -> Self` y `fn cabe_en(&self, otro: &Rectangulo) -> bool`.
