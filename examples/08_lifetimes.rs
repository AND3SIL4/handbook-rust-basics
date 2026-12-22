//! # Capítulo 8 — Lifetimes (tiempos de vida)
//!
//! 📓 De tus notas: `basics/src/_crates_main.rs`. A pesar del nombre del
//! archivo, el contenido trata de **lifetimes**, no de crates:
//!   • `Resaltado<'a>` con `primera_palabra`
//!   • `Extracto<'a>` con `impl Display` y `longitud`
//! ➕ Añadido: la función `mas_larga` (el ejemplo clásico) y las reglas de elisión.
//!
//! Ejecutar:  cargo run --example 08_lifetimes
//! Teoría:    capitulos/08-lifetimes.md

use std::fmt;

// ── 1. Struct que guarda una referencia ──────────────────────────────────

/// Si un struct guarda una REFERENCIA, hay que decir cuánto vive.
/// `'a` se lee: "un Resaltado no puede vivir más que el texto al que apunta".
struct Resaltado<'a> {
    texto: &'a str,
}

impl<'a> Resaltado<'a> {
    /// Devuelve la primera palabra del texto (hasta el primer espacio).
    ///
    /// Por las reglas de elisión, `&self -> &str` se interpreta como
    /// "el resultado vive lo que vive `self`". Si quisiéramos que viviera tanto
    /// como el TEXTO original (más que el Resaltado), escribiríamos `-> &'a str`.
    fn primera_palabra(&self) -> &'a str {
        self.texto.split(' ').next().unwrap_or("")
    }
}

// ── 2. Struct con referencia + Display ───────────────────────────────────

#[derive(Debug)]
struct Extracto<'a> {
    parte: &'a str,
}

impl<'a> Extracto<'a> {
    fn longitud(&self) -> usize {
        self.parte.len()
    }
}

/// `'_` = "lifetime anónimo": hay uno, pero no necesito nombrarlo.
impl fmt::Display for Extracto<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "«{}»", self.parte)
    }
}

// ── 3. Funciones con lifetimes ───────────────────────────────────────────

/// Recibe DOS referencias y devuelve una. El compilador no puede adivinar de
/// cuál viene el resultado, así que lo decimos: "el resultado vive tanto como
/// la MÁS CORTA de las dos entradas".
fn mas_larga<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

/// Aquí el resultado SOLO depende de `x`, así que `y` no necesita `'a`.
fn primero_de<'a>(x: &'a str, _y: &str) -> &'a str {
    x
}

/// Reglas de ELISIÓN (por eso casi nunca escribes lifetimes):
///  1. Cada referencia de entrada recibe su propio lifetime.
///  2. Si hay UNA sola entrada, la salida recibe ese lifetime.
///  3. Si una entrada es `&self`/`&mut self`, la salida recibe el de `self`.
fn primera_linea(texto: &str) -> &str {
    // regla 2 → equivale a fn primera_linea<'a>(texto: &'a str) -> &'a str
    texto.lines().next().unwrap_or("")
}

fn main() {
    println!("=== 1. Resaltado ===");
    let libro = String::from("Rust es rápido. Rust es seguro.");
    let primera_frase = libro.split('.').next().unwrap_or("");
    let palabra;
    {
        let r = Resaltado {
            texto: primera_frase,
        };
        println!("Resaltado: {}", r.texto);
        palabra = r.primera_palabra(); // gracias a `-> &'a str`…
    } // …`r` muere aquí, pero `palabra` apunta a `libro`, que sigue vivo
    println!("Primera palabra: {palabra}");

    println!("\n=== 2. Extracto ===");
    let novela = String::from("Llamadme Ismael. Hace unos años...");
    let primera = novela.split('.').next().unwrap_or("");
    let extracto = Extracto { parte: primera };
    println!("{} ocupa {} bytes", extracto, extracto.longitud());
    println!("{extracto:?}");

    println!("\n=== 3. mas_larga ===");
    let a = String::from("cangrejo");
    let resultado;
    {
        let b = String::from("pez");
        resultado = mas_larga(&a, &b);
        println!("La más larga: {resultado}");
    }
    // println!("{resultado}"); // ❌ E0597: `b` no vive lo suficiente
    //   aunque en este caso ganó `a`, el compilador razona con el caso PEOR.

    println!("primero_de: {}", primero_de("uno", "dos"));
    println!("primera_linea: {}", primera_linea("hola\nmundo"));

    println!("\n=== 4. 'static ===");
    // Un literal vive durante TODO el programa: &'static str
    let fijo: &'static str = "estoy en el binario";
    println!("{fijo}");
    // ⚠️ Si el compilador te pide 'static, casi nunca la solución es añadirlo:
    // suele significar que deberías devolver un valor con dueño (String).
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mas_larga_empate_devuelve_la_primera() {
        assert_eq!(mas_larga("ab", "cd"), "ab");
    }

    #[test]
    fn primera_palabra_de_resaltado() {
        let r = Resaltado {
            texto: "hola mundo",
        };
        assert_eq!(r.primera_palabra(), "hola");
    }
}
