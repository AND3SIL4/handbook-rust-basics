# 10 · Iteradores

[Índice](../README.md) · ← [9 · Closures](09-closures.md) · Siguiente → [11 · Smart pointers](11-smart-pointers.md)

> ▶️ `cargo run --example 10_iteradores` · 📄 [`examples/10_iteradores.rs`](../examples/10_iteradores.rs)
> 📓 De tus notas: `_iterators_main.rs` (`Fibonacci` y `Contador`).

## El trait `Iterator`

```rust
trait Iterator {
    type Item;                                   // tipo asociado: qué produce
    fn next(&mut self) -> Option<Self::Item>;    // lo ÚNICO obligatorio
    // … + más de 70 métodos con implementación por defecto
}
```

Tu comentario en las notas lo resume: *"Build my own iterator and gain all the
special methods"*. Implementas `next` y obtienes gratis `map`, `filter`,
`sum`, `zip`, `take`…

### Iterador finito 📓

```rust
impl Iterator for Contador {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.actual < self.limite { self.actual += 1; Some(self.actual) }
        else { None }                           // None = "se acabó"
    }
}
let total: u32 = Contador::new(3).sum();        // 1 + 2 + 3 = 6
```

### Iterador infinito 📓

`Fibonacci::next` siempre devuelve `Some`, así que hay que **limitarlo** antes
de consumirlo:

```rust
let primeros: Vec<u64> = Fibonacci::new().take(10).collect();
let suma_pares: u64 = Fibonacci::new().take(20).filter(|n| n % 2 == 0).sum();
```

⚠️ `Fibonacci::new().sum()` nunca termina (y antes desbordaría el `u64`).

## Tres formas de iterar una colección

| Método | Produce | La colección… | En un `for` |
|---|---|---|---|
| `iter()` | `&T` | sigue disponible | `for x in &v` |
| `iter_mut()` | `&mut T` | sigue disponible, modificada | `for x in &mut v` |
| `into_iter()` | `T` | **se consume** | `for x in v` |

## Adaptadores (perezosos) y consumidores

Los **adaptadores** devuelven otro iterador y **no hacen nada** hasta que un
**consumidor** los recorre:

```rust
let iter = v.iter().map(|x| { println!("procesando"); x * 10 });
// nada impreso todavía
let r: Vec<_> = iter.collect();   // ahora sí
```

| Adaptadores | | Consumidores | |
|---|---|---|---|
| `map` | transformar | `collect` | construir colección |
| `filter` | quedarse con algunos | `sum`, `product` | |
| `filter_map` | filtrar + transformar | `count` | |
| `enumerate` | añadir índice | `min`, `max`, `max_by_key` | |
| `zip` | emparejar dos | `find`, `position` | primer que cumple |
| `take`, `skip` | limitar | `any`, `all` | |
| `take_while`, `skip_while` | limitar por condición | `fold` | acumular |
| `chain` | concatenar | `last`, `nth` | |
| `rev` | invertir | `for_each` | efecto por elemento |
| `flat_map`, `flatten` | aplanar | `partition` | dividir en dos |
| `copied`, `cloned` | `&T` → `T` | | |
| `step_by`, `peekable` | | | |

Solo en slices: `chunks(n)`, `windows(n)`.

### `collect` es polimórfico

El tipo de destino decide qué construye:

```rust
let v: Vec<_>     = iter.collect();
let s: String     = chars.collect();
let m: HashMap<_, _> = pares.collect();
let r: Result<Vec<i32>, _> = textos.iter().map(|s| s.parse::<i32>()).collect();
//     ↑ se detiene en el primer error
```

## ¿Bucles o iteradores?

Los iteradores son tan rápidos como un bucle manual (abstracción de coste
cero) y suelen expresar mejor la intención:

```rust
// 📓 tu area_total
let mut counter = 0.0;
for forma in formas { counter += forma.area(); }
counter
// idiomático
formas.iter().map(|f| f.area()).sum()
```

Usa un `for` cuando haya efectos laterales complejos o `break` con lógica.

## Ejercicios

1. Iterador `Potencias { base, actual }` que produzca `1, base, base², …`; suma
   las 10 primeras potencias de 2.
2. Con una sola cadena de iteradores: de `"3,x,10,-2,7"`, suma los números
   positivos válidos.
3. Implementa `Iterator` para un `Rango { desde, hasta, paso }` y compáralo con `(a..b).step_by(p)`.
4. Reescribe `contiene_numeros` del capítulo 5 como `.filter(..).count()`.
