# Sistema Solar 3D en Rust

Simulador interactivo de un sistema solar con 8 planetas y una nave espacial navegable en tercera persona.

<img width="540" height="397" alt="Image" src="https://github.com/user-attachments/assets/95c171b6-4c5c-4a0a-935e-ec96d01f6e50" />

<img width="1141" height="745" alt="Image" src="https://github.com/user-attachments/assets/e02a874d-3776-4bf1-a1a1-0e84091f5591" />

Link: https://youtu.be/wCJ8Z_r37cM

## Características

- **8 Cuerpos Celestes**: Sol, Mercurio, Venus, Tierra, Marte, Júpiter, Saturno y Urano
- **Nave Espacial**: Modelo 3D personalizado con seguimiento de cámara
- **Teletransporte Instantáneo**: Viaja a cualquier planeta presionando 1-8
- **Skybox Dinámico**: Estrellas parpadeantes con múltiples colores
- **Órbitas en Tiempo Real**: Simulación física de movimiento orbital

## Controles

| Tecla | Acción |
|-------|--------|
| **W / A / S / D** | Mover cámara (adelante/izquierda/atrás/derecha) |
| **Q / E** | Subir / Bajar |
| **Flechas** | Rotación orbital de cámara |
| **1 - 8** | Teletransporte a planetas |
| **F** | Alternar entre primera y tercera persona |
| **O** | Mostrar/ocultar órbitas planetarias |
| **ESC** | Salir |

## Mapeo de Planetas

| Tecla | Planeta |
|-------|---------|
| **1** | Sol |
| **2** | Mercurio |
| **3** | Venus |
| **4** | Tierra |
| **5** | Marte |
| **6** | Júpiter |
| **7** | Saturno |
| **8** | Urano |


## Instalación y Ejecución

# Clonar el repositorio
git clone https://github.com/JPLopez23/P3G.git
cd P3G

# Compilar y ejecutar
cargo run --release
