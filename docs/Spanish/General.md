# Español

| <span style="font-size: 16px;">[Introducción](#introducción)</span>  | <span style="font-size: 16px;">[Funciones](#funciones)</span> |  <span style="font-size: 16px;">[Compilación y ejecución](#compilación-y-ejecución)</span>  |   <span style="font-size: 16px;">[Archivos en tiempo de ejecución](#archivos-en-tiempo-de-ejecución)</span>   | <span style="font-size: 16px;">[Guía de uso](#guía-de-uso)</span> | <span style="font-size: 16px;">[Licencia](#licencia)</span>  |
|:--------------------------------------------------------------------:|:-------------------------------------------------------------:|:-------------------------------------------------------------------------------------------:|:-------------------------------------------------------------------------------------------------------------:|:-----------------------------------------------------------------:|:------------------------------------------------------------:|

---

## Introducción

`Newbee Toy` es una caja de herramientas ligera para el escritorio de Windows, construida con Rust + Slint. No es una herramienta multiplataforma de uso general — las funciones principales dependen de las API de Windows, enfocándose en el procesamiento de archivos y operaciones auxiliares del sistema.

## Funciones

| Módulo                      | Descripción                                                                                                                                                                                                                                                                     |
|-----------------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Newbee Rename               | Renombrado por lotes de archivos y carpetas en un directorio. Admite reemplazo simple, reemplazo con expresiones regulares, control de mayúsculas/minúsculas, sintaxis de contador, vista previa, eliminación de filas de vista previa y deshacer el último renombrado exitoso. |
| Newbee Icon                 | Escanea `.exe`, `.dll`, `.icl`, `.ico` en busca de recursos de iconos extraíbles y exporta como `.ico`. Admite escaneo de archivo único o directorio; agrega automáticamente números secuenciales en conflictos de nombre.                                                      |
| Newbee Unlock               | Consulta procesos que usan el destino; también utiliza Windows Restart Manager para archivos. Los directorios se consultan con un presupuesto de 4 segundos. Solo permite terminar procesos normales del usuario y sesión actuales. |
| Newbee System Environment   | Lee, edita, guarda, carga y aplica instantáneas de variables de entorno del sistema de Windows. Admite un editor dedicado de valores de variables y confirmación en dos pasos antes de aplicar.                                                                                 |

## Compilación y ejecución

### Requisitos

- Windows
- Toolchain de Rust con `cargo`

### Ejecución en desarrollo

```powershell
cargo run --release
```

### Compilación para publicación

```powershell
cargo build --release
```

El ejecutable se encuentra normalmente en:

```text
target/release/NewbeeToy.exe
```

## Archivos en tiempo de ejecución

El programa trata el directorio del ejecutable como el directorio de la aplicación y utiliza los siguientes archivos:

| Ruta                   | Propósito                                                                                                                                                              |
|------------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `%LOCALAPPDATA%/RoeyQian/NewbeeToy/base.toml`     | Configuración principal en texto TOML — almacena el estado de la ventana, idioma, rutas recientes, etc.                                                                |
| `%LOCALAPPDATA%/RoeyQian/NewbeeToy/general.toml` | Configuración TOML de texto — almacena las listas de rutas por grupo del módulo de estilo de carpetas.                                                                 |
| `%LOCALAPPDATA%/RoeyQian/NewbeeToy/system.toml`  | Configuración TOML de texto — almacena instantáneas preestablecidas de variables de entorno del sistema.                                                               |
| `assets/lang/*.toml`   | Tablas de idioma en tiempo de ejecución. La app solo lee los TOML correspondientes y no genera ni escribe archivos de traducción.                                      |
| `assets/fonts/*.otf`   | Recursos de fuentes en tiempo de ejecución. `icon.ico` e `icon.png` se empaquetan directamente en el exe.                                                             |

La configuración es TOML editable. En el primer inicio, la aplicación crea los archivos que falten, `base.toml`, `general.toml` y `system.toml`, en `%LOCALAPPDATA%\RoeyQian\NewbeeToy` (normalmente `%USERPROFILE%\AppData\Local\RoeyQian\NewbeeToy`) y lee y escribe la configuración allí.

La compilación no copia recursos ni genera configuración. Coloque `assets/fonts` y `assets/lang` junto a `NewbeeToy.exe`; los recursos solo se leen desde esa ubicación.

## Guía de uso

### Newbee Rename

Flujo básico:

1. Seleccione el directorio de destino.
2. Ingrese `Buscar` y `Reemplazar con`.
3. Opcionalmente active `Distinguir mayúsculas/minúsculas`, `Habilitar regex`, `Habilitar sintaxis de contador`.
4. Haga clic en `Leer directorio`.
5. Haga clic en `Aplicar cambios` para generar la vista previa de renombrado.
6. Revise la tabla de vista previa y el registro; elimine las filas que no desee procesar.
7. Haga clic en `Ejecutar renombrado`.
8. Haga clic en `Deshacer último renombrado` si necesita revertir.

Limitaciones:

- Solo se procesan los elementos directamente dentro del directorio seleccionado — sin recursión.
- Tanto archivos como carpetas aparecen en la vista previa.
- Un texto de búsqueda vacío no produce ninguna acción de renombrado.
- El nombre de destino no debe contener los caracteres ilegales de Windows `\ / : * ? " < > |`, ni terminar con un espacio o punto.
- Los errores o conflictos de nombre en la vista previa bloquearán la ejecución.
- Deshacer solo registra el último plan de renombrado exitoso.

Sintaxis del contador:

```text
<IncNr[:inicio[:paso[:relleno]]]>
```

Ejemplos:

```text
<IncNr:01>           -> 01, 02, 03, ...
<IncNr:10:-1:2>      -> 10, 09, 08, ...
File_<IncNr:1:1:3>   -> File_001, File_002, ...
```

### Newbee Icon

Flujo básico:

1. Seleccione un archivo o directorio de entrada.
2. Haga clic en `Escanear elementos extraíbles`.
3. Revise la vista previa; elimine las filas que no desee exportar.
4. Seleccione un directorio de salida.
5. Haga clic en `Iniciar extracción`.

Detalles de implementación:

- Compatible con `.exe`, `.dll`, `.icl`, `.ico`.
- Cuando la entrada es un directorio, solo se escanean los archivos directos — sin recursión.
- Los archivos `.ico` de entrada se copian directamente.
- Para `.exe`, `.dll`, `.icl`, se lee el primer grupo de iconos disponible y se escribe como `.ico`.
- En conflictos de nombre de archivo de salida, se generan automáticamente sufijos como `_2`, `_3` para evitar sobrescrituras.

### Newbee Unlock

Flujo básico:

1. Seleccione el archivo o directorio de destino.
2. Haga clic en `Detectar bloqueos`.
3. Revise la lista de procesos bloqueantes; elimine las filas que no desee manejar.
4. Haga clic en `Eliminar bloqueos` — el programa intentará terminar los procesos regulares restantes.

Límites de seguridad:

- El objetivo puede ser un archivo o directorio.
- Solo consulta el destino y sus entradas, sin enumerar ni duplicar identificadores de otros procesos ni habilitar privilegios de depuración. El presupuesto es de 4 segundos; puede haber resultados incompletos o llamadas individuales del sistema que superen ese tiempo.
- Los objetivos bajo directorios del sistema de Windows están bloqueados para liberación.
- No se permite terminar procesos del sistema, críticos, protegidos, de otro usuario o de otra sesión. Antes de terminar se verifican la ruta y la hora de creación en el mismo identificador de proceso; cualquier fallo bloquea la operación.
- "Eliminar bloqueos" esencialmente termina procesos — utilícelo solo en procesos de aplicaciones conocidas de origen identificable.

### Newbee System Environment

Este módulo edita las variables de entorno del sistema, correspondientes a la clave de registro:

```text
HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment
```

Normalmente se requieren privilegios de administrador.

Flujo recomendado:

1. Al entrar al módulo, haga clic primero en `Cargar sistema` para cargar las variables actuales del sistema en la tabla de vista previa.
2. Para agregar una nueva variable, complete `Ruta del valor` y `Nombre de variable`, luego haga clic en `Agregar variable`.
3. Para editar una variable existente, haga clic en `Editar` en la fila de la tabla y ajuste las entradas en el editor de valores emergente.
4. Para eliminar una variable, haga clic en `Eliminar` en la fila de la tabla.
5. Puede hacer clic en `Guardar preajuste` para guardar la instantánea actual de la vista previa, o usar `Cargar preajuste` para fusionar variables preajustadas en la vista previa actual.
6. El primer clic en `Aplicar` solo muestra los recuentos de adiciones, actualizaciones y eliminaciones.
7. Haga clic en `Aplicar` nuevamente para escribir realmente en las variables de entorno del sistema.

Notas importantes:

- La tabla de vista previa se trata como la instantánea final de variables del sistema.
- Al aplicar, las variables que existen en el sistema pero no en la tabla de vista previa serán eliminadas.
- Por lo tanto, antes de modificar las variables de entorno del sistema, se recomienda encarecidamente hacer clic primero en `Cargar sistema` y luego realizar adiciones, ediciones y eliminaciones.
- Los valores de variable que contienen referencias de estilo `%NOMBRE%` se escriben como `REG_EXPAND_SZ`; de lo contrario, normalmente se escriben como `REG_SZ`.
- Después de escribir, el programa transmite `WM_SETTINGCHANGE`, pero es posible que algunas aplicaciones en ejecución aún necesiten reiniciarse para leer las nuevas variables de entorno.

### Precauciones

- El renombrado por lotes, la terminación de procesos y la modificación de variables de entorno del sistema pueden causar efectos irreversibles.
- Antes de operar con datos de producción, pruebe sus reglas en un directorio de prueba.
- El módulo Sys Env requiere especial cuidado: si aplica un pequeño conjunto de variables de vista previa sin cargar primero las variables del sistema, las variables del sistema que no estén presentes en la vista previa podrían ser eliminadas.

## Licencia

Este proyecto está licenciado bajo la Apache License 2.0. Consulte [LICENSE](../../LICENSE).
