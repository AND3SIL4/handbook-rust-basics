# 6 · Genéricos

[Índice](../README.md) · ← [5 · Errores](05-errores.md) · Siguiente → [7 · Traits](07-traits.md)

> ▶️ `cargo run --example 06_genericos` · 📄 [`examples/06_genericos.rs`](../examples/06_genericos.rs)
> 📓 De tus notas: `_generics_main.rs` (`mayor`, `Punto<T>`, `Punto<T, U>`, `intercambiar`).

## Funciones genéricas

```rust
fn mayor<T: PartialOrd>(lista: &[T]) -> &T {
    let mut mayor = &lista[0];
    for elemento in lista {
        if elemento > mayor { mayor = elemento; }
    }
    mayor
}
```

- `<T>` declara un **parámetro de tipo**.
- `T: PartialOrd` es un **trait bound**: "T debe poder compararse con `>`".
  Sin él: `error[E0369]: binary operation '>' cannot be applied to type 'T'`.
- Devolver `&T` evita exigir `Copy` o `Clone`.

La misma función sirve para `i32`, `char`, `f64` y `&str`, y el compilador
genera una versión optimizada para cada uno (**monomorfización**): los
genéricos **no tienen coste en ejecución**.

⚠️ `mayor(&[])` entra en pánico en `lista[0]`. El ejemplo incluye
`mayor_seguro` que devuelve `Option<&T>` usando `?` sobre `iter.next()`.

## Structs genéricos

```rust
struct PuntoIgual<T> { x: T, y: T }       // x e y del MISMO tipo
struct Punto<T, U>   { x: T, y: U }       // pueden ser distintos
```

```rust
impl<T, U> Punto<T, U> {
    fn intercambiar(self) -> Punto<U, T> {
        Punto { x: self.y, y: self.x }
    }
}
```

`intercambiar` toma `self` **por valor**: consume el punto y mueve sus campos al
nuevo. No hace falta `Clone`.

### 📓 Corrección sobre el original

```rust
let p = Punto { x: 5, y: 'a' };
let q = p.intercambiar();
let another = q.intercambiar()        // ❌ faltaba el `;`
println!("x = {}, y = {}", q.x, q.y); // ❌ y además `q` ya se había movido
```

Al corregir el `;` aparece el segundo error, `E0382: borrow of moved value: q`,
porque `intercambiar` consumió `q`. En el manual se usa el nuevo valor `r`.

## `impl` para tipos concretos

```rust
impl Punto<f64, f64> {
    fn distancia_al_origen(&self) -> f64 { … }
}
```

Este método **solo existe** en `Punto<f64, f64>`.

## Varias restricciones y `where`

```rust
fn mostrar<A: Display, B: Display + PartialOrd>(a: &A, b: &B) { … }

fn resumen<T>(lista: &[T]) -> String
where
    T: Display + PartialOrd,
{ … }
```

Son equivalentes; `where` se lee mejor cuando hay muchas restricciones.

## Ya los conocías

`Option<T>`, `Result<T, E>`, `Vec<T>` y `HashMap<K, V>` son tipos genéricos
normales de la librería estándar.

## Ejercicios

1. Escribe `fn menor_y_mayor<T: PartialOrd>(lista: &[T]) -> Option<(&T, &T)>`.
2. Crea `struct Par<T> { a: T, b: T }` con un método `mayor(&self) -> &T` que
   solo exista si `T: PartialOrd` (pista: `impl<T: PartialOrd> Par<T>`).
3. Crea `struct Pila<T> { elementos: Vec<T> }` con `apilar`, `desapilar -> Option<T>`,
   `cima -> Option<&T>` y `esta_vacia`.
