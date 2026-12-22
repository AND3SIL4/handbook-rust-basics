//! Patrón **newtype**: envolver un tipo primitivo para darle reglas propias.
//!
//! 📓 De tus notas: `basics/src/main.rs` (test con `#[should_panic]`).

/// Un porcentaje garantizado entre 0 y 100.
///
/// El campo es privado (`u32` sin `pub`): desde fuera del módulo **solo** se
/// puede crear con [`Porcentaje::new`] o [`Porcentaje::try_new`], así que la
/// regla 0..=100 nunca se puede saltar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Porcentaje(u32);

impl Porcentaje {
    /// Crea un porcentaje. **Entra en pánico** si `valor > 100`.
    ///
    /// ```should_panic
    /// manual_rust::porcentaje::Porcentaje::new(150); // 💥 panic
    /// ```
    pub fn new(valor: u32) -> Porcentaje {
        if valor > 100 {
            panic!(
                "El porcentaje debe estar entre 0 y 100 y el valor es: {}",
                valor
            )
        }
        Porcentaje(valor)
    }

    /// Versión que **no** entra en pánico: devuelve un `Result`.
    /// Normalmente es la opción preferida para datos que vienen del usuario.
    ///
    /// ```
    /// use manual_rust::porcentaje::Porcentaje;
    ///
    /// assert!(Porcentaje::try_new(50).is_ok());
    /// assert!(Porcentaje::try_new(101).is_err());
    /// ```
    pub fn try_new(valor: u32) -> Result<Porcentaje, String> {
        if valor > 100 {
            Err(format!("{valor} no está entre 0 y 100"))
        } else {
            Ok(Porcentaje(valor))
        }
    }

    /// Devuelve el valor interno.
    pub fn valor(&self) -> u32 {
        self.0
    }

    /// Aplica el porcentaje a una cantidad.
    ///
    /// ```
    /// use manual_rust::porcentaje::Porcentaje;
    /// assert_eq!(Porcentaje::new(25).de(200.0), 50.0);
    /// ```
    pub fn de(&self, cantidad: f64) -> f64 {
        cantidad * self.0 as f64 / 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "entre 0 y 100")]
    fn porcentaje_mayor_de_100() {
        Porcentaje::new(101);
    }

    #[test]
    fn limites_validos() {
        assert_eq!(Porcentaje::new(0).valor(), 0);
        assert_eq!(Porcentaje::new(100).valor(), 100);
    }

    #[test]
    fn try_new_devuelve_error() -> Result<(), String> {
        // Un test también puede devolver Result: si es Err, el test falla.
        let p = Porcentaje::try_new(10)?;
        assert_eq!(p.valor(), 10);
        Ok(())
    }
}
