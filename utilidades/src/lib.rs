//! # utilidades
//!
//! Crate de librería que forma parte del workspace `manual_rust`.
//! Origen: `mi_app/utilidades` (generado con `cargo new utilidades --lib`).
//!
//! Lo usa el ejemplo `13_modulos`:
//! ```text
//! cargo run --example 13_modulos
//! ```

/// Suma dos números sin signo de 64 bits.
///
/// ```
/// assert_eq!(utilidades::add(2, 2), 4);
/// ```
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

/// Convierte un texto a "Título": primera letra en mayúscula, resto en minúscula.
///
/// ```
/// assert_eq!(utilidades::titulo("fERRIS"), "Ferris");
/// assert_eq!(utilidades::titulo(""), "");
/// ```
pub fn titulo(texto: &str) -> String {
    let mut letras = texto.chars();
    match letras.next() {
        None => String::new(),
        Some(primera) => {
            primera.to_uppercase().collect::<String>() + &letras.as_str().to_lowercase()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }

    #[test]
    fn titulo_con_tildes() {
        assert_eq!(titulo("ángel"), "Ángel");
    }
}
