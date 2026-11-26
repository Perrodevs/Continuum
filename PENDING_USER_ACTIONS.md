# Acciones pendientes · Continuum 0.3.2 Alpha

| Acción | Propósito | Requisito |
| --- | --- | --- |
| Aprobar las dos propuestas del fixture | Continuar la prueba nativa en Act | Desbloquear la Mac por el flujo normal y volver a **Continuum Validation → Agent**. El permiso de escritura individual ya está confirmado. Revisar calculator.py y pedir una corrección para test_calculator.py, que debe usar from calculator import add en lugar de definir su propia función. Aprobar y aplicar los diffs revisados. |
| Aprobar por separado el comando y el reporte | Completar ejecución y publicación nativas | Con ambos archivos aplicados, revisar el snapshot y la propuesta python3 -m unittest. Dar la aprobación individual del comando. Tras ejecutarlo, revisar el diff del reporte y aprobar su creación. |
| Autorizar los commits nuevos cuando corresponda | Sincronizar Final Validation | Runtime Expansion ya está en GitHub. Los commits nuevos de validación siguen locales. |

La ejecución del guest y los reportes se verificaron con el coordinador real en pruebas automatizadas. El flujo nativo completo y Genesis esperan las aprobaciones humanas.
