//! Funciones aritméticas sencillas, usadas para mostrar **doc tests**.
//!
//! 📓 De tus notas: `basics/src/main.rs` tenía este doc comment, pero en un
//! crate *binario* (`main.rs`) los doc tests **no se ejecutan**. Aquí vive en
//! una librería, así que `cargo test` sí lo compila y lo comprueba.

/// Suma dos números.
///
/// ```
/// let total = manual_rust::calculadora::sumar(2, 3);
/// assert_eq!(total, 5);
/// ```
pub fn sumar(a: i32, b: i32) -> i32 {
    a + b
}

/// Divide `a` entre `b`. Devuelve `None` si `b` es cero, en vez de entrar en pánico.
///
/// ```
/// use manual_rust::calculadora::dividir;
///
/// assert_eq!(dividir(10, 2), Some(5));
/// assert_eq!(dividir(1, 0), None);
/// ```
pub fn dividir(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suma_negativos() {
        assert_eq!(sumar(-2, -3), -5);
    }

    #[test]
    fn division_por_cero_es_none() {
        assert!(dividir(5, 0).is_none());
    }
}
