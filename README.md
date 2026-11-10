# IRO

Catálogo de escritorio de las 348 combinaciones y 159 colores de *A Dictionary of Color Combinations* de Sanzo Wada. La app permite buscar combinaciones, ver cada paleta en una pantalla propia y copiar códigos HEX.

Los datos integrados vienen de [sanzo-wada.dmbk.io/assets/colors.json](https://sanzo-wada.dmbk.io/assets/colors.json).

## Ejecutar

```sh
cargo run
```

## Crear AppImage

Requiere Docker. El script compila en Ubuntu 18.04 (glibc 2.27) y empaqueta sin incluir la pila gráfica del anfitrión. El artefacto es para Linux x86_64 y necesita una sesión gráfica X11 o Wayland.

```sh
./packaging/build-appimage.sh
```

El artefacto queda como `IRO-0.1.0-x86_64.AppImage`.
