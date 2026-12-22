# 12 · Concurrencia

[Índice](../README.md) · ← [11 · Smart pointers](11-smart-pointers.md) · Siguiente → [13 · Módulos y crates](13-modulos-crates-workspaces.md)

> ▶️ `cargo run --example 12_concurrencia` · 📄 [`examples/12_concurrencia.rs`](../examples/12_concurrencia.rs)
> 📓 De tus notas: `_concurrency_main.rs` (`Arc<Mutex>` y `thread::scope`).

*"Fearless concurrency"*: las mismas reglas de ownership del capítulo 2 hacen
que los **data races sean errores de compilación**.

## Crear hilos

```rust
let handle = thread::spawn(move || {
    // trabajo…
    42
});
let resultado = handle.join().unwrap();   // espera y recoge el valor
```

`move` es obligatorio si el closure usa variables locales: el hilo podría vivir
más que la función que lo creó.

## Estado compartido: `Arc<Mutex<T>>` 📓

```rust
let total = Arc::new(Mutex::new(0));
let mut handles = Vec::new();

for cantidad in pedidos {
    let total = Arc::clone(&total);       // un Arc por hilo
    handles.push(thread::spawn(move || {
        let mut valor = total.lock().unwrap();
        *valor += cantidad;
    }));                                  // el candado se libera solo aquí
}
for h in handles { h.join().unwrap(); }
```

### Por qué `Rc<RefCell>` no compila 📓

Tu comentario original: *"Rc y RefCell no son seguros entre hilos: cámbialos
por Arc y Mutex"*. El motivo:

| Monohilo | Multihilo | Diferencia |
|---|---|---|
| `Rc<T>` | `Arc<T>` | contador **atómico** |
| `RefCell<T>` | `Mutex<T>` / `RwLock<T>` | bloqueo real en vez de pánico |
| `Cell<usize>` | `AtomicUsize` | operaciones atómicas |

El compilador lo comprueba con dos traits automáticos:

- **`Send`**: el valor se puede *mover* a otro hilo. `Rc` no lo es.
- **`Sync`**: el valor se puede *compartir* (`&T`) entre hilos. `RefCell` no lo es.

```text
error[E0277]: `Rc<RefCell<i32>>` cannot be sent between threads safely
```

### Sobre `lock().unwrap()`

`lock()` devuelve `Err` solo si otro hilo **entró en pánico** con el candado
cogido ("mutex envenenado"). `unwrap()` es la práctica habitual.

⚠️ **Deadlock**: si un hilo bloquea A y luego B, y otro bloquea B y luego A,
ambos esperan para siempre. Mantén los candados el menor tiempo posible y en un
orden fijo.

## `thread::scope`: prestar sin `Arc` 📓

```rust
let (izq, der) = numeros.split_at(3);
let (a, b) = thread::scope(|s| {
    let h1 = s.spawn(|| izq.iter().sum::<i32>());
    let h2 = s.spawn(|| der.iter().sum::<i32>());
    (h1.join().unwrap(), h2.join().unwrap())
});
```

El scope **garantiza** que todos los hilos terminan antes de salir, así que
pueden tomar **prestados** datos locales: sin `move`, sin `Arc`, sin `'static`.
Si tus hilos no tienen que sobrevivir a la función, es la opción más simple.

## Canales: compartir comunicando

```rust
let (tx, rx) = mpsc::channel();
for id in 0..3 {
    let tx = tx.clone();
    thread::spawn(move || tx.send(format!("hola {id}")).unwrap());
}
drop(tx);                        // ⚠️ si no, `rx` espera para siempre
for msg in rx { println!("{msg}"); }
```

*mpsc* = varios productores, un consumidor. El valor enviado se **mueve** al
receptor.

## ¿Qué usar?

| Situación | Herramienta |
|---|---|
| Dividir un trabajo y esperar el resultado | `thread::scope` |
| Productores → consumidor | `mpsc::channel` |
| Estado compartido que muchos modifican | `Arc<Mutex<T>>` |
| Se lee mucho, se escribe poco | `Arc<RwLock<T>>` |
| Un contador o bandera | `AtomicUsize`, `AtomicBool` |
| Paralelizar iteradores | crate [`rayon`](https://docs.rs/rayon) (`par_iter()`) |
| E/S concurrente (red, miles de tareas) | `async`/`await` + [`tokio`](https://tokio.rs) |

## Ejercicios

1. Calcula en paralelo, con `thread::scope` y `chunks`, la suma de los
   cuadrados de `1..=1_000_000` usando 4 hilos.
2. Productor/consumidor: 3 hilos envían números aleatorios por un canal y el
   hilo principal calcula la media.
3. Cambia `Arc::new(Mutex::new(0))` por `Rc::new(RefCell::new(0))` en
   `total_pedidos` y lee el error completo.
4. Reescribe `total_pedidos` usando `AtomicI32` en vez de `Mutex`.
