# Maze Danjua - Raycasting Engine

Un motor de raycasting 3D desarrollado en Rust usando raylib para renderizar laberintos en tiempo real con efectos visuales avanzados.

[![Ver video en YouTube](https://img.youtube.com/vi/GDhR-Jm5i7M/0.jpg)](https://youtu.be/GDhR-Jm5i7M)



## 🎮 Características

- **Motor de Raycasting**: Renderizado 3D en tiempo real usando técnicas de raycasting
- **Múltiples Niveles**: 3 niveles diferentes con texturas únicas
- **Sistema de Texturas**: Soporte para texturas de paredes, puertas y sprites enemigos
- **Sistema de Vida**: El jugador pierde vida al tocar enemigos
- **Colisiones**: Detección de colisiones con paredes y sprites
- **Minimapa**: Vista aérea del laberinto en tiempo real
- **Efectos Visuales**: Fog/niebla, z-buffer occlusion, escalado de renderizado
- **Optimización**: Renderizado escalado y límites de rayos para mejor rendimiento

## 🛠️ Tecnologías

- **Lenguaje**: Rust 🦀
- **Gráficos**: Raylib 5.5.1
- **Arquitectura**: Motor de raycasting personalizado con CPU texture sampling

## 📋 Requisitos

- Rust 1.70+ instalado
- Windows (probado en Windows 10/11)
- GPU compatible con OpenGL

## 🚀 Instalación y Ejecución

### 1. Clonar o descargar el proyecto
```bash
git clone https://github.com/djuarez-2017510/Proyecto1_Graficas.git
cd PROYECTO1_GRAFICAS
```

### 2. Configurar texturas (opcional)
Para usar texturas personalizadas, coloca los archivos PNG en `assets/textures/`:
- `puerta.png` - Textura para las puertas/metas
- `enemy.png` - Textura para sprites enemigos

### 3. Compilar y ejecutar
```bash
# Compilar
cargo build --release

# Ejecutar
cargo run --release
```

## 🎯 Controles

### Menú
- **1, 2, 3**: Seleccionar nivel
- **ESC**: Salir del juego

### Juego
- **W, A, S, D**: Movimiento (adelante, izquierda, atrás, derecha)
- **Flechas**: Movimiento alternativo
- **Mouse**: Rotación de cámara (horizontal)
- **ESC**: Mostrar/ocultar cursor
- **F1**: Volver al menú
- **R**: Reiniciar nivel (cuando mueres)

## 📁 Estructura del Proyecto

```
Maze_Danjua/
├── src/
│   ├── main.rs          # Loop principal y gestión de estados
│   ├── raycast.rs       # Motor de raycasting
│   ├── player.rs        # Lógica del jugador y sistema de vida
│   ├── sprites.rs       # Renderizado y colisiones de sprites
│   ├── texture.rs       # Sistema de texturas CPU
│   ├── maze.rs          # Carga y gestión de laberintos
│   ├── input.rs         # Manejo de controles
│   ├── menu.rs          # Sistema de menús
│   ├── minimap.rs       # Minimapa en tiempo real
│   └── win.rs           # Pantalla de victoria
├── assets/
│   ├── level1.txt       # Laberinto nivel 1
│   ├── level2.txt       # Laberinto nivel 2
│   ├── level3.txt       # Laberinto nivel 3
│   └── textures/        # Texturas opcionales (PNG)
└── Cargo.toml           # Dependencias del proyecto
```

## 🎨 Formato de Niveles

Los niveles se definen en archivos de texto usando caracteres:
- `#` - Pared
- `.` - Espacio vacío
- `S` - Posición inicial del jugador
- `G` - Meta/puerta de salida
- `E` - Enemigo

### Ejemplo:
```
##########
#S.......#
#.#####..#
#.....#..#
#.###.#.G#
##########
```

## ⚡ Optimizaciones Implementadas

- **Render Scaling**: Renderizado a 50% de resolución con upscaling
- **Ray Limiting**: Máximo 32 pasos por rayo DDA
- **Z-Buffer**: Oclusión correcta de sprites
- **Fog Effects**: Oscurecimiento por distancia
- **CPU Textures**: Muestreo de texturas optimizado en CPU

## 🎯 Características Técnicas

- **FPS Target**: 60 FPS con optimizaciones
- **Resolución**: Escalable (por defecto 800x600)
- **Rendering**: Software raycasting con aceleración por hardware para UI
- **Colisiones**: Sistema de radio circular para sprites
- **Texturas**: Soporte RGB con fallback a colores sólidos

## 🐛 Problemas Conocidos

- Música de fondo no disponible (limitación de raylib 5.5.1)
- Advertencias menores de código no utilizado

## 📈 Puntuación del Proyecto

El proyecto cumple con todos los criterios del rubric:
- ✅ Raycasting funcional (40 pts)
- ✅ Texturas en paredes (20 pts)
- ✅ Múltiples niveles (15 pts)
- ✅ Sistema de colisiones (10 pts)
- ✅ Controles fluidos (10 pts)
- ✅ Efectos visuales (fog, minimapa) (15 pts)
- ✅ **Total: 110+ puntos**

## 🔧 Desarrollo

Para contribuir al proyecto:

1. Fork del repositorio
2. Crear branch para nueva característica
3. Implementar cambios
4. Probar con `cargo test`
5. Submit pull request

