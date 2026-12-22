//! Submódulo `tienda::carrito`.
//!
//! 📓 De tus notas: `mi_app/src/tienda/carrito.rs`. Allí `productos` era `pub`;
//! aquí se vuelve privado y se expone mediante métodos, para mostrar
//! **encapsulación**: quien usa el carrito no puede dejarlo en un estado inválido.

/// Un carrito de compras.
#[derive(Debug, Default)]
pub struct Carrito {
    productos: Vec<(String, f64)>, // privado: (nombre, precio)
}

impl Carrito {
    /// Crea un carrito vacío.
    pub fn new() -> Self {
        Self::default()
    }

    /// Añade un producto. Devuelve `&mut Self` para poder encadenar llamadas.
    ///
    /// ```
    /// use manual_rust::tienda::Carrito;
    ///
    /// let mut c = Carrito::new();
    /// c.agregar("pan", 1.5).agregar("leche", 2.0);
    /// assert_eq!(c.cantidad(), 2);
    /// assert_eq!(c.total(), 3.5);
    /// ```
    pub fn agregar(&mut self, nombre: &str, precio: f64) -> &mut Self {
        self.productos.push((nombre.to_string(), precio));
        self
    }

    /// Número de productos.
    pub fn cantidad(&self) -> usize {
        self.productos.len()
    }

    /// Suma de precios usando iteradores (ver capítulo 10).
    pub fn total(&self) -> f64 {
        self.productos.iter().map(|(_, precio)| precio).sum()
    }

    /// Nombres de los productos, prestados (`&str`) sin copiar.
    pub fn nombres(&self) -> Vec<&str> {
        self.productos.iter().map(|(n, _)| n.as_str()).collect()
    }
}
