# Preguntas frecuentes

## ¿Qué necesito para jugar en Windows?

Descarga el [ejecutable para Windows de 64 bits](https://github.com/cblemke/snake-macroquad/releases/latest/download/snake-circuito-windows-x64.exe) y ábrelo. No necesitas instalar las herramientas de compilación. Si quieres conservar tus mapas y récords, guárdalo en una carpeta donde puedas escribir: esos datos se guardan desde el directorio de trabajo.

## ¿Cómo compilo una versión modificada?

- **Windows:** para compilar, necesitas Rust estable con el destino MSVC y las herramientas de C++ y el SDK de Windows. Desde Developer PowerShell, en la raíz del proyecto, ejecuta `cargo build --release --locked --target x86_64-pc-windows-msvc`. El ejecutable queda en `target/x86_64-pc-windows-msvc/release/snake-plantilla.exe`.
- **Linux:** para ejecutar necesitas X11 o XWayland y un controlador con OpenGL. Para compilar con audio, utiliza las bibliotecas de desarrollo de ALSA (`libasound2-dev` en Debian y Ubuntu). `cargo run --locked` compila y abre el juego. En WSL, ese comando sin un destino explícito genera un binario de Linux, no un `.exe`.

## ¿Por qué oigo los efectos pero no hay música?

La pista de fondo es opcional; los efectos vienen incluidos. Pon un archivo Ogg Vorbis en `src/sound/snake-arcade.ogg` dentro del directorio desde donde ejecutas el juego. Usa una pista que tengas permiso de distribuir si vas a compartir tu versión.

## Si aparece «Audio thread died» en WSLg

Si antes se lee `Can't open PCM device` o `Unknown PCM default`, el problema está en la salida de audio. El ejecutable de Windows no usa ALSA. El binario de Linux sí, y WSLg envía el sonido a Windows mediante PulseAudio.

En Ubuntu o Debian, instala el puente de ALSA a PulseAudio solo si falta y vuelve a abrir el juego:

```sh
sudo apt install libasound2-plugins
cargo run --locked
```

Si ALSA sigue buscando una tarjeta local, configura su salida predeterminada en `~/.asoundrc` con `pcm.!default { type pulse }` (adapta el bloque si ya tienes una configuración). En una sesión WSLg normal, `PULSE_SERVER` apunta a `unix:/mnt/wslg/PulseServer`. No necesitas arrancar otro servidor de audio dentro de WSL.
