# Crear y editar niveles

## Desde el juego

1. Abre **Creador de mapas** en el menú. Usa **Nuevo** para partir de un tablero básico o las flechas y **Cargar** para abrir un nivel de campaña o un archivo propio.
2. Cambia las filas y columnas con **−** y **+**. Si quieres recortar un borde que contiene una pieza, muévela o bórrala primero.
3. **Salida** coloca la cabeza de la serpiente: deja dos celdas vacías a su izquierda. Con **Puerta**, pulsa el borde o la casilla inmediatamente exterior correspondiente. Con **Patrulla**, pulsa los dos extremos del recorrido en la misma fila o columna; no puede pisar comida, trampas, la salida, la entrada de la puerta u otra patrulla. **Trampa** coloca obstáculos fijos. **Borrar** o el clic derecho eliminan puntos, trampas y patrullas.
4. Los puntos se numeran en el orden de aparición. Con **Punto**, haz clic en uno para seleccionarlo: **Antes** y **Después** cambian su posición en la secuencia, y **Punto doble ×2** cambia su valor. Mantén **Mayús** al pulsar una casilla libre para mover el punto seleccionado. Un clic normal en una casilla libre añade un nuevo punto al final.
5. Con **Probar mapa** juegas solo ese tablero. Pulsa **Volver al editor** para recuperar el mismo borrador. Antes de probar o guardar, el juego avisa si faltan puntos, la serpiente no puede dar el primer paso o las trampas aíslan algún destino. No puede garantizar que todos los recorridos funcionen con una serpiente larga: eso es lo que compruebas al jugar.
6. **Guardar mapa propio** crea `mapas/mapa-001.snake` (o el siguiente nombre libre) en el directorio desde donde se ejecuta el juego. Al cargar un archivo propio, **Guardar cambios** actualiza ese archivo. Los mapas incorporados de campaña nunca se sobrescriben desde el editor.

Para importar o compartir, coloca un archivo `.snake` en la carpeta `mapas/`; aparecerá al volver a entrar en el editor desde el menú. Puedes renombrar los archivos fuera del juego. Para cambiar permanentemente un nivel de la campaña, copia el mapa guardado al archivo correspondiente en [niveles/](../niveles/), actualiza su ruta de prueba y vuelve a compilar. El juego incluye los diez mapas de esa carpeta en el ejecutable.

## Formato de archivo

La cuadrícula de texto se separa de las instrucciones con una línea en blanco. Las coordenadas empiezan arriba a la izquierda en `(0, 0)`, primero la columna y luego la fila. `.` es suelo, `S` es la cabeza inicial mirando a la derecha y `#` es una trampa fija.

```text
.......
..S....
.......
.......
.......

door 7 3
3 1
3 3 2
patrol 5 0 6 0 2
```

- **`door x y`** indica una casilla inmediatamente exterior, alineada con una casilla libre del borde. Aquí `(7, 3)` está fuera de un tablero de siete columnas.
- **`x y`** coloca un punto; añade **`2`** al final para que valga doble. El orden de esas líneas es el de aparición. La puerta se abre tras la última recogida, pero los bonus no forman parte del mapa.
- **`patrol x1 y1 x2 y2 intervalo`** configura el tramo y los pasos de la serpiente que pasan entre movimientos del obstáculo. En el ejemplo se mueve cada dos pasos. Las patrullas reinician su posición al repetir un nivel.

Se pueden importar los mapas antiguos con `*` y, opcionalmente, letras `a`–`z`. La puerta antigua se desplaza al borde transitable más cercano; al guardar se escribe el formato nuevo.

## Diseñar una campaña

Si sustituyes un nivel, juega una solución y anota cada paso: `R` derecha, `D` abajo, `L` izquierda y `U` arriba. Separa con un espacio cada tramo que acaba al comer un punto o cruzar la puerta. En el ejemplo, la secuencia es `R DD RRRR`; el último paso cruza el borde. Sustituye la línea de ese nivel en [rutas.txt](../src/game/rutas.txt) y ejecuta:

```sh
cargo test every_campaign_level_has_a_solution_with_the_full_snake
```

La prueba indica nivel, tramo y paso si la solución deja de funcionar. También comprueba que el área desciende, la cuota aumenta, las trampas empiezan en el nivel 5 y las patrullas en el 7. Si cambias esas decisiones de diseño, adapta las expectativas en [tests.rs](../src/game/tests.rs).
