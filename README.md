# Snake · Circuito

**Un Snake de diez niveles y una plantilla en español para crear tu propio arcade con Rust y Macroquad.**

Recoge puntos, esquiva trampas y decide cuándo cruzar la puerta. Cuando te apetezca cambiar las reglas, el juego incluye un **creador de mapas** para diseñar tus propios tableros y probarlos en el acto.

[Empezar a jugar](#arranque) · [Crear un mapa](#creador-de-mapas) · [Ampliar el juego](#ampliar-la-plantilla)

![Partida de Snake · Circuito: serpiente verde, cuadrícula oscura y un punto dorado en el primer nivel.](docs/campana.png)

## Arranque

Instala [Rust estable](https://rustup.rs/) y ejecuta estos comandos desde un escritorio gráfico:

```sh
git clone https://github.com/cblemke/snake-macroquad.git
cd snake-macroquad
cargo run --locked
```

En Linux necesitas X11 o XWayland y OpenGL. Para compilar con audio instala las bibliotecas de desarrollo de ALSA si no las tienes (`libasound2-dev` en Debian y Ubuntu). Los efectos vienen incluidos; para añadir música, pon una pista Ogg Vorbis en `src/sound/snake-arcade.ogg`. El juego la carga al arrancar desde la raíz del proyecto y funciona sin ella.

| Acción | Controles |
| --- | --- |
| Girar | Flechas o WASD |
| Empezar o reintentar | Intro |
| Pausar o reanudar | P o Esc |
| Silenciar o restaurar el sonido | M |

### La campaña

- **Crece y decide cuándo salir.** Cada recogida añade un segmento; los puntos morados con **2** cuentan doble. Al completar la cuota, la puerta aparece justo fuera del tablero. Si no la cruzas, puedes seguir recogiendo bonus para mejorar el récord del nivel.
- **Cada vez queda menos espacio.** Los tableros pasan de 16 × 13 a 12 × 8. Desde el nivel 5 hay trampas y desde el 7, patrullas móviles. Si chocas, reintentas el nivel actual.
- **El último nivel pone a prueba tu ruta.** Son 44 objetos, 52 puntos contando los dobles y una serpiente de 47 casillas al abrir la puerta. Cerca de llenar el tablero, la serpiente deja de crecer para que quede sitio para los bonus.

## Creador de mapas

Abre **Creador de mapas** en el menú, carga un nivel o empieza uno nuevo. Coloca la salida, la puerta, los puntos y las trampas; también puedes definir el recorrido de una patrulla. Con **Probar mapa** juegas tu diseño y vuelves al mismo borrador. Los niveles propios se guardan aparte, sin sobrescribir la campaña.

![Creador de mapas de Snake · Circuito: puntos numerados, trampas, patrullas y herramientas de edición.](docs/editor.png)

La [guía del editor](docs/niveles.md) explica los controles, el formato de los mapas y cómo incorporar un diseño a la campaña.

## Ampliar la plantilla

La [guía de ampliación](docs/ampliar.md) propone dos primeras modificaciones: añadir un freno y diseñar un potenciador. Empieza por el módulo que corresponda a lo que quieras cambiar:

| Quiero cambiar… | Abro… |
| --- | --- |
| Mapas y orden de la campaña | [niveles/](niveles/) y [levels.rs](src/levels.rs) |
| Coordenadas, crecimiento y colisiones | [grid.rs](src/grid.rs) y [game.rs](src/game.rs) |
| Controles, pausa y velocidad de la serpiente | [play.rs](src/play.rs) |
| Dibujo del tablero y menús | [view.rs](src/view.rs) |
| Herramientas del editor y archivos propios | [editor.rs](src/editor.rs) y [library.rs](src/editor/library.rs) |
| Sonidos y volúmenes | [audio.rs](src/audio.rs) y [créditos de audio](src/sound/CREDITOS.md) |

### Comprobar cambios

```sh
cargo fmt --all -- --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

La prueba de campaña reproduce una ruta por nivel con las reglas reales. Así verifica que es posible recoger los puntos, esquivar las patrullas y cruzar las diez puertas.

### Si aparece «Audio thread died» en WSLg

Si antes se lee `Can't open PCM device` o `Unknown PCM default`, el problema es la salida de audio. Macroquad usa ALSA en Linux, pero WSLg envía el sonido a Windows mediante PulseAudio y normalmente no expone una tarjeta en `/dev/snd`.

En Ubuntu o Debian, instala el puente de ALSA a PulseAudio si falta y vuelve a abrir el juego:

```sh
sudo apt install libasound2-plugins
cargo run --locked
```

Si ALSA sigue intentando abrir una tarjeta, configura su salida predeterminada en `~/.asoundrc` con `pcm.!default { type pulse }` (adapta el bloque si ya tienes una configuración). En una sesión WSLg normal, `PULSE_SERVER` apunta a `unix:/mnt/wslg/PulseServer`. No hace falta arrancar otro servidor de audio dentro de WSL.
