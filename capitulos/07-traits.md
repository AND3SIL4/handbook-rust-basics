# 7 · Traits

[Índice](../README.md) · ← [6 · Genéricos](06-genericos.md) · Siguiente → [8 · Lifetimes](08-lifetimes.md)

> ▶️ `cargo run --example 07_traits` · 📄 [`examples/07_traits.rs`](../examples/07_traits.rs)
> 📓 De tus notas: `_traits_main.rs` (`Forma`, `Box<dyn Forma>`), `mi_app/src/main.rs`
> (`Saludo` con método por defecto) y el `impl Display for Extracto`.

## Definir e implementar

Un trait es un **contrato**: un conjunto de métodos que un tipo promete tener.

```rust
trait Forma {
    fn area(&self) -> f64;
    fn nombre(&self) -> String;

    fn describir(&self) -> String {               // implementación por defecto
        format!("{}: {:.2}", self.nombre(), self.area())
    }
}

impl Forma for Circulo {
    fn area(&self) -> f64 { PI * self.radio * self.radio }
    fn nombre(&self) -> String { "Círculo".into() }
    // `describir` se hereda… o se puede sobrescribir
}
```

### Métodos por defecto 📓

```rust
trait Saludo {
    fn hola(&self) -> String { String::from("hola") }
}
struct Ferris;
impl Saludo for Ferris {}     // cuerpo vacío: usa el por defecto
```

## Dos formas de usar traits

### Estático: genéricos / `impl Trait`

```rust
fn imprimir(f: &impl Forma) { … }
fn imprimir<T: Forma>(f: &T) { … }   // equivalente
```

- El tipo concreto se conoce **al compilar** → una copia por tipo, llamadas directas.
- Muy rápido, pero una colección tendría que ser de un **solo** tipo concreto.

### Dinámico: `dyn Trait` 📓

```rust
let formas: Vec<Box<dyn Forma>> = vec![
    Box::new(Rectangulo { ancho: 2.0, alto: 3.0 }),
    Box::new(Circulo { radio: 1.0 }),
];

fn area_total(formas: &[Box<dyn Forma>]) -> f64 {
    formas.iter().map(|f| f.area()).sum()
}
```

- Permite **mezclar tipos** distintos en una misma colección.
- El método se busca **al ejecutar** (vtable): un pequeño coste.
- `dyn Forma` no tiene tamaño conocido, así que siempre va detrás de un
  puntero: `Box<dyn …>`, `&dyn …`, `Rc<dyn …>`.

| | `impl Trait` / `<T: Trait>` | `dyn Trait` |
|---|---|---|
| Se resuelve | al compilar | al ejecutar |
| Colecciones heterogéneas | ❌ | ✅ |
| Rendimiento | máximo | casi igual (una indirección) |
| Tamaño del binario | crece con cada tipo | una sola copia |

💡 `area_total` en tus notas usaba un bucle con acumulador; con iteradores es
una línea (capítulo 10).

## Traits de la librería estándar

Implementarlos integra tus tipos con el lenguaje:

| Trait | Habilita | Cómo |
|---|---|---|
| `Display` | `{}` | a mano |
| `Debug` | `{:?}` | `#[derive]` |
| `Clone`, `Copy` | `.clone()`, copia | `#[derive]` |
| `PartialEq`, `PartialOrd` | `==`, `<` | `#[derive]` o a mano |
| `Default` | `T::default()` | `#[derive]` o a mano |
| `From<X>` | `T::from(x)` y **gratis** `x.into()` | a mano |
| `Add`, `Sub`, `Mul`… | operadores `+ - *` | a mano |
| `Iterator` | `for`, `map`, `filter`… | a mano (capítulo 10) |
| `Drop` | código al liberar | a mano (capítulo 11) |

```rust
impl Add for Vector2 {
    type Output = Vector2;                // tipo asociado
    fn add(self, otro: Vector2) -> Vector2 { … }
}
let c = a + b;
```

## Regla del huérfano

Puedes implementar un trait para un tipo solo si **el trait o el tipo** son de
tu crate. No puedes implementar `Display` para `Vec<T>` (ambos son de `std`).
Solución: un newtype (`struct MiLista(Vec<T>)`).

## Ejercicios

1. Añade `Triangulo { base, altura }` a las formas y un método por defecto
   `fn es_grande(&self) -> bool` (área > 10).
2. Implementa `Display` para `Rectangulo` y `Circulo`. ¿Puedes hacer `println!("{}", forma)`
   con un `Box<dyn Forma>`? (pista: `trait Forma: Display`, un *supertrait*).
3. Implementa `Sub` y `Mul<f64>` para `Vector2`.
4. Ordena `formas` por área: `formas.sort_by(|a, b| a.area().total_cmp(&b.area()))`.
