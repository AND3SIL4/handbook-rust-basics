//! # Capítulo 12 — Concurrencia
//!
//! 📓 De tus notas: `basics/src/_concurrency_main.rs`
//!   • Total de pedidos con `Arc<Mutex<i32>>` (y por qué `Rc<RefCell>` no compila)
//!   • `thread::scope` para sumar dos mitades de un vector sin `Arc`
//! ➕ Añadido: canales (mpsc), RwLock, atómicos, Send/Sync.
//!
//! Ejecutar:  cargo run --example 12_concurrencia
//! Teoría:    capitulos/12-concurrencia.md

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::Duration;

fn main() {
    println!("=== 1. thread::spawn + join ===");
    spawn_basico();

    println!("\n=== 2. Estado compartido: Arc<Mutex<T>> ===");
    println!("Total de artículos: {}", total_pedidos(&[3, 5, 2, 7]));

    println!("\n=== 3. thread::scope: prestar sin Arc ===");
    let numeros = vec![1, 2, 3, 4, 5, 6];
    let (a, b) = suma_en_dos_hilos(&numeros);
    println!("{a} + {b} = {}", a + b);

    println!("\n=== 4. Canales: comunicar enviando mensajes ===");
    canales();

    println!("\n=== 5. RwLock y atómicos ===");
    rwlock_y_atomicos();
}

fn spawn_basico() {
    let nombre = String::from("trabajador");
    // `move` es obligatorio: el hilo puede vivir más que esta función, así que
    // debe ser DUEÑO de lo que usa.
    let handle = thread::spawn(move || {
        for i in 1..=3 {
            println!("  {nombre}: paso {i}");
            thread::sleep(Duration::from_millis(5));
        }
        42 // el hilo puede devolver un valor
    });
    // join() espera a que termine y recoge su resultado (Err si el hilo hizo panic)
    let resultado = handle.join().unwrap();
    println!("el hilo devolvió {resultado}");
}

/// Varios hilos suman en el mismo contador.
///
/// ¿Por qué no `Rc<RefCell<i32>>`? (estaba comentado en tus notas)
///   - `Rc` actualiza su contador SIN sincronización → no es `Send`.
///   - `RefCell` comprueba préstamos SIN sincronización → no es `Sync`.
///
///   El compilador lo rechaza (E0277: `Rc<...>` cannot be sent between threads safely).
///
/// Equivalentes seguros entre hilos:
///   Rc      → Arc   (Atomic Reference Counted)
///   RefCell → Mutex (o RwLock)
fn total_pedidos(pedidos: &[i32]) -> i32 {
    let total = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();

    for &cantidad in pedidos {
        let total = Arc::clone(&total); // un Arc por hilo
        handles.push(thread::spawn(move || {
            // lock() bloquea hasta obtener acceso exclusivo. Devuelve un
            // "guard": al salir de ámbito se libera el candado automáticamente.
            let mut valor = total.lock().unwrap();
            *valor += cantidad;
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    *total.lock().unwrap()
}

/// `thread::scope` garantiza que todos los hilos terminan ANTES de salir del
/// bloque, así que pueden tomar PRESTADOS datos locales (sin `move`, sin Arc).
fn suma_en_dos_hilos(numeros: &[i32]) -> (i32, i32) {
    let (izquierda, derecha) = numeros.split_at(numeros.len() / 2);
    thread::scope(|s| {
        let h1 = s.spawn(|| izquierda.iter().sum::<i32>());
        let h2 = s.spawn(|| derecha.iter().sum::<i32>());
        (h1.join().unwrap(), h2.join().unwrap())
    })
}

fn canales() {
    // mpsc = multiple producer, single consumer
    let (tx, rx) = mpsc::channel::<String>();

    for id in 0..3 {
        let tx = tx.clone(); // cada productor necesita su propio emisor
        thread::spawn(move || {
            tx.send(format!("hola desde el hilo {id}")).unwrap();
        });
    }
    drop(tx); // soltamos el emisor original; si no, `rx` esperaría para siempre

    // Iterar sobre rx recibe hasta que TODOS los emisores se han soltado
    let mut recibidos: Vec<String> = rx.iter().collect();
    recibidos.sort(); // el orden de llegada no está garantizado
    for m in recibidos {
        println!("  recibido: {m}");
    }
}

fn rwlock_y_atomicos() {
    // RwLock: muchos lectores A LA VEZ, o un escritor. Útil si se lee mucho y se escribe poco.
    let config = RwLock::new(String::from("modo=normal"));
    {
        let l1 = config.read().unwrap();
        let l2 = config.read().unwrap();
        println!("lectores simultáneos: {l1} / {l2}");
    }
    *config.write().unwrap() = String::from("modo=turbo");
    println!("tras escribir: {}", config.read().unwrap());

    // Atómicos: para contadores simples, sin candado.
    let visitas = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..1000 {
                    visitas.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!(
        "visitas (4 hilos × 1000) = {}",
        visitas.load(Ordering::Relaxed)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn total_correcto() {
        assert_eq!(total_pedidos(&[3, 5, 2, 7]), 17);
    }

    #[test]
    fn suma_dos_hilos() {
        assert_eq!(suma_en_dos_hilos(&[1, 2, 3, 4, 5]), (3, 12));
    }
}
