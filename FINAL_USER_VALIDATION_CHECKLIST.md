# Validación final con el usuario

## A. Voz física

**Dónde.** En **Continuum Release Validation**, con un chat local ficticio sin proyecto. En **Voice Settings**, conserva apagado **Send completed voice turns automatically**.

| Qué hacer | Resultado esperado | Cómo reportar una falla | ¿Bloquea el RC? |
| --- | --- | --- | --- |
| Abre **Voice Mode**, pulsa **Start recording** y concede tú el permiso de macOS. Elige español en **Voice Settings** y dicta «La biblioteca abre a las nueve». Detén la grabación, edita el texto y elige **Use in Chat**. Repite en inglés con “The library opens at nine”. | El medidor responde, aparece **Transcribing**, se puede editar y **Use in Chat** deja un borrador sin enviarlo. | Indica idioma, paso, estado visible y si el medidor, editor o borrador apareció. | Sí |
| En **Voice Settings**, activa **Play eligible completed replies**. Usa **Voice conversation** con un modelo local admitido. Revisa una frase ficticia que pida una respuesta breve en texto plano y pulsa **Send and continue**. Escucha la respuesta e interrúmpela con **Cancel** mientras diga **Speaking**. | El mensaje se envía con la acción explícita, la respuesta se oye y la cancelación detiene la reproducción. | Indica si hubo respuesta de Chat, estado **Speaking**, audio audible y detención. | Sí |
| Cancela una toma durante **Recording**. Después inicia otra y cierra con **⌘Q**. Reabre el perfil. | La cancelación no produce transcripción. Al regresar no queda captura activa ni se recupera la toma cancelada como mensaje. | Indica si la ventana quedó activa, apareció un borrador o siguió el indicador de micrófono. | Sí |
| Retira el permiso de la app de validación en **Ajustes del Sistema → Privacidad y seguridad → Micrófono**. Vuelve o reabre la app si macOS lo solicita. Después habilita de nuevo el permiso y repite una toma corta. | Con acceso denegado no hay captura. La interfaz indica cómo recuperarlo y la grabación vuelve al habilitarlo. | Indica el estado de permiso de macOS y el mensaje mostrado por la app. | Sí |

## B. VoiceOver

**Dónde.** En **Continuum Release Validation**. Activa VoiceOver desde el menú de Accesibilidad de macOS o con **⌘F5**, según tu teclado. Usa **Tab**, **Mayús+Tab** y el comando de activación de VoiceOver.

| Qué hacer | Resultado esperado | Cómo reportar una falla | ¿Bloquea el RC? |
| --- | --- | --- | --- |
| Recorre Setup Wizard, Simple, Advanced, Chat, Historial, Configuración, Modelos y Memoria. | Se anuncian el nombre del control, el paso o selección y el estado pertinente. El recorrido sigue un orden comprensible. | Indica pantalla, tecla, control y qué anunció VoiceOver. | Sí |
| Recorre Voice Mode, un diálogo con error y una revisión de Agent. Cierra con el control habitual y revisa el foco. | Se anuncian la disponibilidad del dictado, los errores y el estado de aprobación. El foco vuelve al control que abrió la vista. Aprobar y ejecutar son acciones separadas. | Indica el último control anunciado y dónde terminó el foco. | Sí |

[Guía de VoiceOver de Apple](https://support.apple.com/guide/voiceover/welcome/mac)

## C. GitHub

**Opcional para 1.0 RC.** Si decides validarlo, designa un repositorio privado desechable con datos ficticios y autoriza por separado REST y MCP. En **Plugin Manager** introduce tú una credencial de corta duración para ese repositorio, con **Contents: Read** y **Metadata: Read**, mediante el diálogo seguro de Keychain. Confirma que solo se leen metadatos del repositorio, ramas y commits recientes, y que un acceso fuera del ámbito se rechaza. Revoca el token en GitHub y quita la conexión de Continuum. Reporta transporte, operación y error redactado. El [protocolo de integración](docs/GITHUB_INTEGRATION.md) detalla la comprobación.

## D. Distribución Apple

**Bloquea 1.0 RC.** El titular autorizado de un equipo activo del **Apple Developer Program** debe proporcionar en la Mac de firma un certificado **Developer ID Application** válido con su clave privada en Keychain y un perfil autorizado de **Notarytool** para ese equipo. La inscripción individual exige mayoría de edad local y una cuenta Apple con autenticación de dos factores. El titular puede coordinar la firma en un equipo autorizado. Autoriza por separado el envío del DMG revisado a Apple. El resultado esperado es **Accepted**, ticket adjunto y aceptado por Gatekeeper, e instalación limpia en una cuenta o Mac de prueba. Reporta el resultado de Apple, el diagnóstico de Gatekeeper y la versión de macOS, sin credenciales. [Requisitos de Apple](https://developer.apple.com/help/account/membership/program-enrollment/) · [Certificados Developer ID](https://developer.apple.com/help/account/certificates/create-developer-id-certificates) · [Procedimiento](docs/MACOS_DISTRIBUTION.md)
