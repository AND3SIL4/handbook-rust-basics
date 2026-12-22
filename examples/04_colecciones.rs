//! # Capítulo 4 — Colecciones: Vec, String y HashMap
//!
//! ➕ Material añadido. Tus notas usan `Vec` y `String` en casi todos los
//! ejercicios; aquí están reunidas las operaciones más comunes.
//!
//! Ejecutar:  cargo run --example 04_colecciones
//! Teoría:    capitulos/04-colecciones.md

use std::collections::{HashMap, HashSet};

fn main() {
    println!("=== 1. Vec<T> ===");
    vectores();

    println!("\n=== 2. String ===");
    strings();

    println!("\n=== 3. HashMap<K, V> ===");
    hashmaps();

    println!("\n=== 4. Ejemplo: contar palabras ===");
    let texto = "el gato y el perro y el pez";
    let mut conteo: Vec<(&str, usize)> = contar_palabras(texto).into_iter().collect();
    conteo.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0))); // por frecuencia, luego alfabético
    println!("{conteo:?}");
}

// `Vec::new()` + `push` es didáctico; clippy sugeriría `vec![10, 20]`.
#[allow(clippy::vec_init_then_push)]
fn vectores() {
    let mut v: Vec<i32> = Vec::new();
    v.push(10);
    v.push(20);
    let mut w = vec![3, 1, 2]; // macro vec!

    // Acceso: [] entra en pánico si el índice no existe; .get() devuelve Option
    println!("v[0] = {}", v[0]);
    println!("v.get(9) = {:?}", v.get(9));

    // Recorrer: por referencia (&), por referencia mutable (&mut) o consumiendo
    for x in &mut w {
        *x *= 10; // `*` desreferencia para modificar el valor apuntado
    }
    w.sort();
    println!(
        "w = {w:?}, len = {}, contiene 20: {}",
        w.len(),
        w.contains(&20)
    );

    let ultimo = w.pop(); // Option<i32>
    println!("pop → {ultimo:?}, queda {w:?}");

    w.extend([7, 7, 8]);
    w.dedup(); // quita duplicados CONSECUTIVOS
    w.retain(|&x| x != 8); // conserva solo los que cumplen
    println!("tras extend/dedup/retain: {w:?}");

    // Un Vec de un enum permite "tipos mezclados"
    #[derive(Debug)]
    enum Celda {
        Entero(i64),
        Texto(String),
    }
    let fila = vec![Celda::Entero(3), Celda::Texto("hola".into())];
    for celda in &fila {
        match celda {
            Celda::Entero(n) => println!("  entero: {n}"),
            Celda::Texto(t) => println!("  texto:  {t}"),
        }
    }
}

fn strings() {
    let mut s = String::from("Hola");
    s.push(',');
    s.push_str(" mundo");
    let s2 = s.clone() + "!"; // `+` consume el String de la izquierda
    let s3 = format!("{s} / {s2}"); // format! no consume nada
    println!("{s3}");

    // NO se puede indexar con s[0]: un String es UTF-8 y un "carácter" puede
    // ocupar de 1 a 4 bytes. Se recorre con .chars() o .bytes().
    let palabra = "Ñandú";
    println!("chars: {:?}", palabra.chars().collect::<Vec<_>>());
    println!(
        "bytes: {}, chars: {}",
        palabra.len(),
        palabra.chars().count()
    );

    // Métodos útiles
    let linea = "  Rust,Go,Python  ";
    let lenguajes: Vec<&str> = linea.trim().split(',').collect();
    println!("{lenguajes:?}");
    println!("{}", "ferris".to_uppercase());
    println!("{}", "a-b-c".replace('-', "+"));
    println!("empieza por 'Ru': {}", "Rust".starts_with("Ru"));

    // Parsear: devuelve Result, porque puede fallar (capítulo 5)
    let n: i32 = "42".parse().unwrap();
    let error = "abc".parse::<i32>();
    println!("parse: {n}, {error:?}");
}

fn hashmaps() {
    let mut stock: HashMap<String, u32> = HashMap::new();
    stock.insert("manzana".to_string(), 5);
    stock.insert("pera".to_string(), 2);

    // get devuelve Option<&V>
    match stock.get("manzana") {
        Some(n) => println!("manzanas: {n}"),
        None => println!("no hay manzanas"),
    }

    // entry API: insertar si no existe y modificar en un solo paso
    *stock.entry("pera".to_string()).or_insert(0) += 10;
    *stock.entry("kiwi".to_string()).or_insert(0) += 1;

    // El orden de un HashMap NO está garantizado: ordenamos para mostrar
    let mut claves: Vec<_> = stock.iter().collect();
    claves.sort();
    println!("{claves:?}");

    stock.remove("kiwi");
    println!("¿hay kiwi? {}", stock.contains_key("kiwi"));

    // HashSet: valores únicos
    let unicos: HashSet<char> = "banana".chars().collect();
    println!("letras distintas en 'banana': {}", unicos.len());
}

/// Las claves son `&str` prestados de `texto`: no copiamos ninguna palabra.
fn contar_palabras(texto: &str) -> HashMap<&str, usize> {
    let mut mapa = HashMap::new();
    for palabra in texto.split_whitespace() {
        *mapa.entry(palabra).or_insert(0) += 1;
    }
    mapa
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuenta_repetidas() {
        let m = contar_palabras("a b a");
        assert_eq!(m["a"], 2);
        assert_eq!(m.get("b"), Some(&1));
        assert_eq!(m.get("z"), None);
    }
}
