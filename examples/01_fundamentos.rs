//! # Capítulo 1 — Fundamentos
//!
//! Variables, mutabilidad, tipos básicos, funciones, expresiones y control de flujo.
//! ➕ Material añadido (no estaba en tus notas) para que el manual empiece desde cero.
//!
//! Ejecutar:  cargo run --example 01_fundamentos
//! Tests:     cargo test --example 01_fundamentos
//! Teoría:    capitulos/01-fundamentos.md

fn main() {
    seccion("1. Variables y mutabilidad");
    variables();

    seccion("2. Tipos escalares y compuestos");
    tipos();

    seccion("3. Funciones y expresiones");
    println!("cuadrado(7) = {}", cuadrado(7));
    println!("signo(-3)   = {}", signo(-3));

    seccion("4. Control de flujo");
    control_de_flujo();

    seccion("5. Formateo con println!");
    formateo();
}

fn seccion(titulo: &str) {
    println!("\n=== {titulo} ===");
}

fn variables() {
    // Las variables son INMUTABLES por defecto.
    let x = 5;
    // x = 6;          // ❌ error[E0384]: cannot assign twice to immutable variable

    // `mut` permite cambiarla.
    let mut contador = 0;
    contador += 1;

    // *Shadowing*: declarar otra variable con el mismo nombre (puede cambiar de tipo).
    let espacios = "   ";
    let espacios = espacios.len(); // ahora es usize
    println!("x = {x}, contador = {contador}, espacios = {espacios}");

    // Constantes: siempre con tipo explícito, en MAYÚSCULAS, evaluadas en compilación.
    const SEGUNDOS_POR_HORA: u32 = 60 * 60;
    println!("Una hora tiene {SEGUNDOS_POR_HORA} segundos");
}

fn tipos() {
    // Enteros: i8 i16 i32 i64 i128 isize  /  u8 u16 u32 u64 u128 usize
    let edad: u8 = 30;
    let temperatura: i32 = -5;
    let grande = 1_000_000u64; // los `_` solo mejoran la lectura

    // Flotantes, booleanos y caracteres (char = 4 bytes, cualquier Unicode)
    let altura: f64 = 1.75;
    let activo: bool = true;
    let cangrejo: char = '🦀';

    // Tuplas: tamaño fijo, tipos mezclados. Se desestructuran o se accede con .0 .1
    let punto: (i32, f64) = (3, 4.5);
    let (a, b) = punto;

    // Arrays: tamaño fijo, un solo tipo. (Para tamaño variable → Vec, capítulo 4)
    let dias = ["lun", "mar", "mié"];
    let ceros = [0; 5]; // [0, 0, 0, 0, 0]

    println!("{edad} {temperatura} {grande} {altura} {activo} {cangrejo}");
    println!("tupla = ({a}, {b}), punto.0 = {}", punto.0);
    println!(
        "dias[1] = {}, ceros = {:?}, len = {}",
        dias[1],
        ceros,
        ceros.len()
    );

    // Conversiones explícitas con `as` (Rust NUNCA convierte números implícitamente)
    let media = (edad as f64 + altura) / 2.0;
    println!("media = {media:.2}");
}

/// En Rust casi todo es una **expresión**. La última expresión de un bloque,
/// SIN punto y coma, es el valor devuelto.
fn cuadrado(n: i32) -> i32 {
    n * n // ← sin `;`. Con `;` sería una sentencia y devolvería `()` → error de tipos
}

fn signo(n: i32) -> &'static str {
    // `if` también es una expresión: ambas ramas deben ser del mismo tipo.
    if n < 0 {
        "negativo"
    } else if n == 0 {
        "cero"
    } else {
        "positivo"
    }
}

fn control_de_flujo() {
    // loop: bucle infinito que puede devolver un valor con `break valor`
    let mut intentos = 0;
    let resultado = loop {
        intentos += 1;
        if intentos == 3 {
            break intentos * 10;
        }
    };
    println!("loop devolvió {resultado}");

    // while
    let mut n = 3;
    while n > 0 {
        print!("{n}… ");
        n -= 1;
    }
    println!("¡despegue!");

    // for sobre rangos: 0..3 excluye el 3, 0..=3 lo incluye
    for i in 0..=3 {
        print!("{i} ");
    }
    println!();

    // for sobre colecciones, con índice
    for (i, fruta) in ["pera", "uva"].iter().enumerate() {
        println!("{i}: {fruta}");
    }

    // match: como un switch, pero debe cubrir TODOS los casos
    let nota = 8;
    let texto = match nota {
        10 => "perfecto",
        7..=9 => "notable",
        5 | 6 => "aprobado",
        _ => "suspenso", // `_` = cualquier otro valor
    };
    println!("nota {nota}: {texto}");
}

fn formateo() {
    let nombre = "Ferris";
    let precio = 9.98765;
    println!("Hola, {nombre}"); // variable capturada en el string
    println!("Hola, {}", nombre); // posicional
    println!("{precio:.2}"); // 2 decimales
    println!("[{:>8}]", "der"); // alinear a la derecha, ancho 8
    println!("[{:<8}]", "izq"); // a la izquierda
    println!("[{:^8}]", "centro"); // centrado
    println!("{:?}", (1, "dos")); // Debug
    println!("{:#?}", vec![1, 2]); // Debug "bonito" (multilínea)
    eprintln!("(esto va a stderr)");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuadrado_funciona() {
        assert_eq!(cuadrado(-4), 16);
    }

    #[test]
    fn signos() {
        assert_eq!(signo(-1), "negativo");
        assert_eq!(signo(0), "cero");
        assert_eq!(signo(9), "positivo");
    }
}
