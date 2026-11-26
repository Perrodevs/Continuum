# Acciones pendientes · Continuum 0.3.2 Alpha

| Acción que requiere intervención | Propósito | Requisito |
| --- | --- | --- |
| Desbloquear la sesión gráfica de la Mac | Completar la revisión nativa de workspace, cambios, aprobaciones, tareas, resize y recuperación | Desbloquea macOS por el flujo normal y avisa cuando se pueda revisar la interfaz. La sesión estaba bloqueada al finalizar la verificación. |

La adquisición de artefactos Alpine y la prueba de virtualización ya se autorizaron. Se firmó el helper local y corrieron las pruebas sin solicitar privilegios de administrador. La integración del coordinador y del helper se verificó con pruebas reales de backend. [Configuración](docs/SANDBOX_SETUP.md) · [Verificación](docs/SANDBOX_VERIFICATION.md)

## Runtime Integration

| Acción | Propósito | Requisito |
| --- | --- | --- |
| Desbloquear macOS por el flujo normal cuando estés disponible | Validar la interfaz nativa del runtime | Revisar el flujo desde Agent, incluyendo Plan/Act, workspace, aprobación exacta, consola en vivo, cancelación y timeout, recuperación, tamaño de ventana y barra lateral. Usar un workspace desechable. |

El coordinador ya arrancó el guest offline y ejecutó los tests mediante la integración Rust. La revisión de artefactos es trabajo pendiente de código. Para publicar estos cambios locales hará falta autorización nueva.
