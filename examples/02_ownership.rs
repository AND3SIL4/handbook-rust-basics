//! # Capítulo 2 — Ownership (propiedad) y borrowing (préstamos)
//!
//! La idea central de Rust. Todo lo demás (lifetimes, smart pointers,
//! concurrencia) se construye sobre esto.
//! ➕ Material añadido: tus notas lo usan en todas partes (`&str`, `&self`,
//! `&mut`) pero no tenían un ejemplo dedicado.
//!
//! Ejecutar:  cargo run --example 02_ownership
//! Teoría:    capitulos/02-ownership.md

fn main() {
    println!("=== 1. Move: el dueño cambia ===");
    movimiento();

    println!("\n=== 2. Copy: tipos simples se copian ===");
    copia();

    println!("\n=== 3. Préstamo inmutable (&T) ===");
    let frase = String::from("hola mundo");
    let n = longitud(&frase); // prestamos; `frase` sigue siendo nuestra
    println!("'{frase}' tiene {n} bytes");

    println!("\n=== 4. Préstamo mutable (&mut T) ===");
    let mut saludo = String::from("Hola");
    agregar_exclamacion(&mut saludo);
    println!("{saludo}");

    println!("\n=== 5. Reglas del borrow checker ===");
    reglas();

    println!("\n=== 6. Slices: préstamos de una parte ===");
    let texto = String::from("Rust es rápido");
    println!("primera palabra: '{}'", primera_palabra(&texto));
    let numeros = [10, 20, 30, 40];
    println!("slice [1..3] = {:?}", &numeros[1..3]);

    println!("\n=== 7. String vs &str ===");
    string_vs_str();
}

fn movimiento() {
    let a = String::from("Ferris"); // `a` es dueña del texto (en el heap)
    let b = a; // MOVE: ahora `b` es la dueña; `a` queda inválida
    // println!("{a}");   // ❌ error[E0382]: borrow of moved value: `a`
    println!("b = {b}");

    // Pasar a una función también mueve:
    let c = String::from("cangrejo");
    consumir(c);
    // println!("{c}");   // ❌ `c` se movió dentro de `consumir`

    // Si de verdad necesitas dos copias independientes: .clone() (copia profunda, tiene coste)
    let d = String::from("original");
    let e = d.clone();
    println!("d = {d}, e = {e}");
} // aquí se liberan `b`, `d`, `e` automáticamente (drop). Sin GC, sin free().

fn consumir(s: String) {
    println!("consumido: {s}");
} // `s` sale de ámbito → se libera la memoria

fn copia() {
    // Los tipos que viven enteros en el stack implementan `Copy`:
    // enteros, flotantes, bool, char, y tuplas/arrays de ellos.
    let x = 5;
    let y = x; // se COPIA, `x` sigue válida
    println!("x = {x}, y = {y}");
}

// A propósito usamos `&String` para el ejemplo; clippy (con razón) sugiere `&str`,
// que acepta más tipos. Ver la sección 7 y el capítulo 2.
#[allow(clippy::ptr_arg)]
fn longitud(s: &String) -> usize {
    s.len()
} // `s` es solo una referencia: no se libera nada

fn agregar_exclamacion(s: &mut String) {
    s.push_str(", mundo!");
}

fn reglas() {
    // REGLA: en cada momento puedes tener
    //   • CUALQUIER número de referencias inmutables (&T), o
    //   • UNA sola referencia mutable (&mut T)
    // …pero nunca ambas a la vez.
    let mut v = vec![1, 2, 3];

    let r1 = &v;
    let r2 = &v; // ✅ varias lecturas a la vez
    println!("{r1:?} {r2:?}");
    // r1 y r2 ya no se usan más abajo → su préstamo TERMINA aquí (NLL)

    let r3 = &mut v; // ✅ ahora sí podemos prestar mutablemente
    r3.push(4);
    println!("{r3:?}");

    // ❌ Esto NO compilaría (E0502):
    // let primero = &v[0];
    // v.push(5);              // push puede re-ubicar el vector en memoria…
    // println!("{primero}");  // …y `primero` apuntaría a memoria liberada
}

/// Recibe `&str` (más flexible que `&String`: acepta ambos) y devuelve un
/// slice que apunta DENTRO del texto original, sin copiarlo.
fn primera_palabra(s: &str) -> &str {
    s.split(' ').next().unwrap_or("")
}

fn string_vs_str() {
    // String  → dueño, en el heap, puede crecer
    // &str    → préstamo (vista) de texto que pertenece a otro
    let literal: &str = "soy un literal"; // vive en el binario: &'static str
    let mut propio: String = literal.to_string(); // o String::from(literal)
    propio.push_str(" (y ahora soy un String)");
    let vista: &str = &propio; // &String se convierte a &str automáticamente

    println!("{literal}\n{vista}");

    // ⚠️ len() cuenta BYTES, no caracteres. Importante en español:
    let palabra = "año";
    println!(
        "'{palabra}': {} bytes, {} caracteres",
        palabra.len(),
        palabra.chars().count()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primera_palabra_sin_espacios() {
        assert_eq!(primera_palabra("hola"), "hola");
        assert_eq!(primera_palabra(""), "");
    }
}
