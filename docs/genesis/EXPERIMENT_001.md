# Project Genesis · Experimento 001 · First Contribution

**Resultado: FAILED.** Continuum no llegó a registrar un plan aprobable ni a ejecutar pruebas. El perfil conservó los tres intentos fallidos y sus checkpoints después de reiniciar.

## Base y método

- Fecha local: 26 de noviembre de 2026, Monterrey. Continuum 0.3.2 Alpha, esquema 8, macOS arm64.
- Base: `db4738b0f2a7472715e4b9a1d1d557dad4b1f0a1`. GitHub confirmó el repositorio privado y la sincronización de los cinco commits de validación en `feature/sandbox-engine`. `main` y `v0.2.1-alpha` conservaron sus referencias.
- Rama local `experiment/genesis-001` en un clon desechable con otro directorio de datos, sin remoto. Se usó una copia local firmada del bundle de validación con identificador independiente. El ejecutable activo de Continuum quedó fuera del workspace. Se copiaron los artefactos del guest al perfil desechable.
- Modelo `qwen/qwen3.5-9b` de LM Studio en loopback, con contexto cargado de 8,192 tokens. Perfil previsto: TypeScript 5.9.3 con Node.js 24.22.3 sobre Alpine arm64. No se inició el guest en este experimento.
- El checkpoint inicial fue el #1. Codex inspeccionó los archivos, administró el perfil y dio retroalimentación en Agent. La tarea asignó a Continuum la autoría de un solo archivo de pruebas. El comando previsto era `node --test --test-reporter=tap tests/token-label.test.mts`, con el test y `src/integrityView.ts` como únicas entradas de ejecución.

## Evidencia

`tokenLabel` recibe un tipo de conteo opcional, como `model_specific` o `mixed`. Las pruebas existentes comprueban la omisión y fragmentos de las dos etiquetas reconocidas. La nueva prueba debía importar directamente el módulo y verificar las etiquetas completas y los casos de respaldo. Los valores numéricos quedan fuera de su firma.

| Paso | Resultado |
| --- | --- |
| Conversación de Agent | Qwen redactó texto libre y, al declarar que no tenía acceso al archivo, supuso tipos como `base64` y `jwt`. Codex canceló al distinguir la conversación del formulario de planificación persistente. |
| Plan estructurado #1 | La ronda de lecturas nativas excedió el presupuesto de contexto. Falló en 6 s. |
| Corrección #1 | Se pidió leer solo las dos rutas de interés. La ronda volvió a exceder el presupuesto. Falló en 5 s. |
| Corrección #2 | Codex leyó ambos archivos con Workspace tools y transmitió el contrato observado por el formulario de Plan. El plan estructurado fue rechazado por la validación de ruta a los 14 s. |
| Persistencia | El checkpoint #4 registró el cierre. Tras apagar y reabrir la misma instancia desechable, Agent mostró el último error. Los checkpoints #1 y #4 seguían presentes junto al #5, de cierre limpio. `integrity_check` devolvió `ok` y `foreign_key_check` no devolvió filas. |

El último diagnóstico fue «Path is excluded or is not a safe workspace-relative path». Codex había sugerido el nombre `tests/token-label.test.mts`. La lectura independiente de `src-tauri/src/agent_workspace.rs` confirmó que el filtro de nombres rechaza componentes que contienen `token`; el nombre sugerido no podía ser aceptado. El registro conserva el error y carece del contenido estructurado rechazado, así que no se atribuye un diff concreto al modelo. Se respetó el límite de dos correcciones.

**Diff generado:** 0 propuestas persistidas y 0 archivos de contribución modificados. **Verificación independiente:** la revisión del contrato y de la regla de rutas fue estática. Hubo 0 pruebas descubiertas o ejecutadas, 0 comandos registrados y 0 aprobaciones de archivos o comandos. La prueba de mutación, el reporte del guest, la limpieza de una VM activa y la comprobación dinámica del aislamiento no aplicaron porque el experimento se detuvo antes de crear el snapshot. El permiso de lectura se restringió al clon. El clon permanecía limpio antes de escribir este informe. La única modificación del clon registrada por Codex es este informe. El checkout original quedó limpio en la base sincronizada.

## Mediciones

- Tres intentos del planificador y dos correcciones supervisadas. Cuatro solicitudes al modelo identificadas por el flujo observado y la implementación: una de conversación cancelada, dos de inspección nativa y una de plan estructurado. El diario conservó seis lecturas y una búsqueda. No se obtuvo un contador HTTP independiente.
- Tiempo del planificador, con resolución de un segundo de SQLite: 6, 5 y 14 s. Tiempo hasta primera propuesta y duración de pruebas: sin medición, porque no hubo propuesta registrada ni ejecución.
- Conversación cancelada: 505 tokens de entrada y 835 de salida estimados según SQLite. El proveedor no dejó contadores registrados para esa respuesta. No se dispone de conteos por solicitud de planificación.
- Desde el lanzamiento del perfil hasta la comprobación posterior al reinicio: aproximadamente 3 min 51 s. Una lectura en reposo después de reiniciar mostró 245,472 KiB de RSS para Continuum. El directorio de artefactos copiado ocupó aproximadamente 174 MiB en disco según `du`. No hubo consumo del guest ni medición del proceso de LM Studio.

## Lecciones para 0.4.0

1. Reservar presupuesto para resultados de herramientas antes de llenar el contexto con el índice. Dar prioridad a rutas explícitas y mostrar qué evidencia llegó al modelo.
2. Distinguir visualmente Conversación de Agent y Plan con herramientas. Mostrar cuándo la conversación carece de acceso a los archivos antes de enviar el encargo.
3. Validar los nombres sugeridos antes de pedir la generación. Cuando una regla conservadora rechace una ruta, identificar la operación y la causa sin mostrar contenido sensible. Un nombre permitido como `tests/integrity-labels.test.mts` evita el bloqueo observado y conserva la política.
4. Registrar tiempos y uso por etapa del planificador, el motivo del rechazo y si un intento llegó al proveedor. Mantener el contenido no aprobado fuera del historial por defecto.

Las capturas sintéticas se guardaron localmente fuera de ambos repositorios. Incluyen el workspace inicial, la planificación, el rechazo, el checkpoint y la recuperación. No se publicó la rama experimental ni se integró el informe al repositorio base.
