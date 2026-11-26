# Acciones pendientes de PoshoDEV · Continuum 0.3.2 Alpha

Estas acciones quedan pendientes mientras no puedas interactuar con la Mac. Puedes retomarlas por separado.

| Acción | Propósito | Requisito exacto |
| --- | --- | --- |
| Desbloquear la sesión de macOS | Verificar la compilación nativa y la nueva revisión de archivos en Terminal | Desbloquea e inicia tu sesión gráfica de forma normal. Indica que la Mac está lista para revisar la interfaz. No hace falta que compartas la contraseña. La prueba usará un workspace desechable con dos archivos de texto y un comando bloqueado. |
| Autorizar la preparación de un invitado de prueba | Probar aislamiento con un Linux arm64 desechable | Autoriza explícitamente obtener una imagen de una fuente oficial y preparar su almacenamiento local cuando se confirme la ruta de integración. Si ya tienes una imagen Linux arm64 que quieras usar, indica su ubicación y procedencia para comprobarla. La instalación de un runtime alternativo requerirá autorización propia si llega a ser necesaria. |
| Responder a avisos legítimos del sistema, si aparecen | Completar instalación o permisos de un backend previamente autorizado | Atiende tú el diálogo local de macOS. Solo procede si el aviso corresponde al software y a la operación aprobados. Actualmente no se ha solicitado elevación ni se ha verificado que haga falta. |

La prueba de aislamiento deberá usar datos sintéticos, un invitado sin red, sin montajes de carpetas personales y sin reenvío de credenciales. También deberá comprobar límites de recursos, cancelación y limpieza antes de conectar el backend a la terminal. Instalar o iniciar una VM por sí solo no habilita los comandos.

## Sandbox Engine

El diagnóstico local confirma soporte de Virtualization.framework. Para avanzar la prueba de arranque se requiere autorización explícita para obtener un kernel e initramfs Linux ARM64 de una fuente oficial, verificar su firma o hashes publicados y preparar el almacenamiento desechable. La ISO Virtual ARM64 de Alpine es una candidata de alrededor de 89 MiB. Reserva aproximadamente 1–2 GiB para preparar la prueba. Falta comprobar el arranque con ese artefacto y preparar Python sin habilitar red en el invitado. Consulta [Sandbox Setup](docs/SANDBOX_SETUP.md).
