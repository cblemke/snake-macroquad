# Ampliar el juego

Cada fotograma, [play.rs](../src/play.rs) lee el teclado y acumula tiempo. Al alcanzar el intervalo, llama una vez a `Game::step` en [game.rs](../src/game.rs). El paso comprueba el destino, aplica colisiones y actualiza la serpiente. Después, [view.rs](../src/view.rs) dibuja el estado resultante; no modifica la partida.

Usa esa separación para decidir dónde colocar tus cambios: **teclas y tiempo en el bucle, reglas en el modelo, píxeles en la vista**. Las reglas trabajan con `Cell` (casillas enteras), no con píxeles.

## Ejercicio 1: mantener Espacio para frenar

Esta extensión cambia solo el reloj. En el método `advance_clock` de [play.rs](../src/play.rs), sustituye la declaración de `interval` por:

```rust
let normal_interval = Level::step_seconds(self.campaign_index.unwrap_or(0));
let interval = if is_key_down(KeyCode::Space) {
    normal_interval * 1.7
} else {
    normal_interval
};
```

El resto del acumulador se queda igual. Usa `is_key_down` para que dure mientras mantienes pulsada la tecla; `is_key_pressed` solo se activa en el fotograma de la pulsación. Actualiza la línea de controles en [view.rs](../src/view.rs) y comprueba que al soltar Espacio recuperas la velocidad normal. Como no cambia las reglas ni la cuadrícula, las rutas de prueba siguen funcionando.

## Ejercicio 2: un potenciador que ralentiza seis pasos

A diferencia del freno, el potenciador tiene posición y duración propias. Empieza con un solo potenciador por nivel:

1. **Mapa.** Acepta el carácter `+` en `Level::parse` de [levels.rs](../src/levels.rs) y guárdalo como `power_up: Option<Cell>` en `Level`. Usa `None` si no existe; si aceptas solo uno, rechaza un segundo `+`. Cambia un `.` libre por `+` en un mapa. Si quieres que el editor lo conserve, añade el símbolo también a `Level::encode` y dibújalo en `Editor::draw_board`.
2. **Reglas.** En `Game`, añade `power_up: Option<Cell>` y `slow_steps: u8`. Inicializa el primero con la posición de `Level` y el segundo a cero en `Game::new`. Recuerda copiar la posición antes de mover `level` al struct.
3. **Recogida.** En `Game::step`, después de confirmar el movimiento (justo tras insertar la cabeza, antes de contabilizar el punto), añade el siguiente bloque. No lo pongas antes de las colisiones: un movimiento inválido no debe consumir el objeto.

   ```rust
   self.slow_steps = self.slow_steps.saturating_sub(1);
   if self.power_up == Some(next) {
       self.power_up = None;
       self.slow_steps = 6;
   }
   ```

4. **Reloj y dibujo.** Expón consultas de solo lectura para la posición del objeto y para saber si `slow_steps > 0`. En [play.rs](../src/play.rs) multiplica el intervalo por el factor elegido mientras el efecto esté activo. En [view.rs](../src/view.rs), convierte la posición con `board.center` y dibuja un icono distinto del punto. El objeto no modifica la cuota ni hace crecer a la serpiente.
5. **Comprobación.** Pasa por el objeto: debe desaparecer y ralentizar los seis pasos siguientes, sin gastarse durante la pausa. Comprueba también que al reintentar vuelve a aparecer y al pasar de nivel no arrastras el efecto. Inicializa el efecto en `Game::new` al cambiar de nivel y restablécelo en `Game::restart_level` al reintentar.

Para una mecánica que sí altera colisiones o crecimiento, añade una prueba pequeña en [tests.rs](../src/game/tests.rs): crea un juego, encola un giro, llama a `step` y comprueba el resultado. No necesitas abrir una ventana para probar una regla.

## Cambiar aspecto, controles o dificultad

- **Colores y formas:** cambia las constantes de color y las funciones de dibujo en [view.rs](../src/view.rs). Para agrandar las casillas visualmente, modifica el tamaño máximo que se pasa a `Board::fit`; para dar más espacio real, añade filas y columnas al mapa.
- **Controles:** añade o sustituye teclas en `pressed_direction` en [play.rs](../src/play.rs). Pasa los giros por `queue_turn` para mantener la regla de un giro por paso y evitar un giro de 180°.
- **Velocidad:** cambia la fórmula en `Level::step_seconds` en [levels.rs](../src/levels.rs). A mayor intervalo, más tiempo entre pasos. Para aumentar el número de puntos o rediseñar los obstáculos, consulta la [guía de niveles](niveles.md).
