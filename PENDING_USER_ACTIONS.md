# Acciones pendientes · Continuum

## Estado vigente

La meta es **1.0.0 de producción**. La compilación actual conserva 0.9.5 Alpha mientras se cierran estas validaciones:

1. El titular del equipo de Apple debe habilitar una identidad **Developer ID Application** válida, con su clave privada disponible en el llavero de la Mac de firma, y configurar un perfil local de `notarytool`. El preflight de esta Mac detectó cero identidades válidas de ese tipo. La aprobación para subir el DMG a Apple se vincula al SHA-256 del artefacto revisado.
2. En una Apple Silicon limpia, comprobar instalación y primer inicio con Gatekeeper activo y el DMG firmado, notarizado y grapado. Incluir la versión mínima declarada, macOS 13.0, para el arranque, la configuración sin modelo y la recuperación local. Probar por separado el primer mensaje con un proveedor que admita el macOS del equipo. Las versiones actuales de LM Studio y Ollama requieren macOS 14 o posterior. Registrar el macOS y el SHA-256 final para cada prueba. [Requisitos de instalación](docs/INSTALLATION.md)
3. Completar VoiceOver hablado sobre configuración inicial, Chat, avisos de error y diálogos de aprobación. Hacerlo con un perfil desechable y datos ficticios.

La prueba real de Telegram queda para cuando quieras hacerla. Requiere un bot dedicado de BotFather, tu propio ID numérico verificado y un perfil desechable. Introduce el token solo en el diálogo nativo de Continuum. El protocolo documenta estado, cancelación, segundo remitente, reinicio y revocación. [Prueba de Telegram](docs/TELEGRAM_COMPANION.md)

Voice Mode permanece desactivado por decisión del usuario. La validación autenticada de GitHub se mantiene diferida. [Estrategia](RELEASE_STRATEGY.md) · [Criterios](docs/RELEASE_READINESS.md) · [Firma y notarización](docs/MACOS_DISTRIBUTION.md)

## Registro histórico

La revisión nativa de Continuity se completó en el perfil desechable. Se verificaron el diagnóstico de fallo, la recuperación, el inspector de contexto, los fragmentos, el diff y la restauración de un respaldo. La revisión humana sigue siendo necesaria para confirmar la cobertura de objetivos expresados en texto libre. El validador comprueba el comando Node TAP cuando se pide con la sintaxis reconocida.

La rama `feature/continuity-engine` queda local. Su publicación y el inicio de Genesis 002 requieren autorizaciones separadas. No hay una acción física de macOS pendiente para estas comprobaciones.

## Genesis 002

No hay una acción pendiente. El último intento autorizado terminó con un rechazo por comando omitido. El diagnóstico y el checkpoint se recuperaron tras reiniciar. [Resultado](docs/genesis/EXPERIMENT_002.md)

## Planning Reliability · 0.4.1 Alpha

No manual macOS action is pending. The native Genesis 003 flow reached guest execution, verified its task and recovered after restart. The implementation and experiment are local. [Genesis 003](docs/genesis/EXPERIMENT_003.md)

## AutoCompact · 0.4.2 Alpha

No macOS unlock or physical authorization is pending. The native Genesis 004 session and its restart were verified. The generated test stays in its disposable clone because standalone TypeScript verification found type errors. A multi-cycle live-model conversation and a 16,384-token comparison were outside the measurements completed in this pass. [Genesis 004](docs/genesis/EXPERIMENT_004.md)

## Verification Engine · 0.4.3 Alpha

No physical macOS action is pending. Genesis 005 used all three correction iterations and remains failed. The generated candidate and the schema 010 profile are isolated. Any fresh supervised contribution should use a new experiment after the structured correction workflow is improved. [Genesis 005](docs/genesis/EXPERIMENT_005.md)

## Connected Intelligence 0.5.1

GitHub account authorization and final native interactive checks are deferred to Project Genesis — Final Validation (0.9.1). No token or window access is needed for 0.6.0 preparation. [Deferred checks](docs/TECHNICAL_DEBT.md#deferred-to-project-genesis--final-validation-091)

## Advanced Intelligence 0.6.0

Computer Use declined access to the disposable native Goal Mode bundle. The signed production build and real provider/backend validation are available. Native workflow review can resume when access to the disposable 0.6.0 window is authorized. Focus on role progression, pause/resume, independent review and restart with no replay. No GitHub access is required.

## 0.6.1 Benchmark Inspector

The signed disposable validation bundle is ready. Computer Use denied native access to Continuum. Native review needs an approved interactive session. Open the Genesis Benchmark sidebar entry against a disposable copy of the checkpoint, inspect a recorded task, exercise pause/resume, and export JSON. The backend and frontend build can be verified independently. The scheduled 0.9.1 authenticated GitHub and native integration checks remain separate.

## 0.6.2 Adaptive Model Intelligence

Genesis 009 completed the authorized download, SHA-256 verification and supervised comparison. It requires no further user action. The installed SmolLM2 test covered routing only. Native interactive verification of the Intelligence Inspector remains deferred. No new interactive authorization was attempted after the earlier denial. Keep the distinct 0.9.1 integration validation deferrals.

## 0.7.0 Personality Engine

The native Studio, file dialogs, real Chat and preview, cancellation and restart were exercised. Exact minimum window size and a full VoiceOver walkthrough remain open. This validation needs no action from the owner to use the current local build. The separately deferred 0.9.1 authenticated integration checks remain open.

## Voice Engine and Automatic Memory

Whisper Base was authorized, downloaded and verified. The artifact remains in disposable validation profiles. Physical validation requires the owner at the Mac. Open the signed **Continuum Memory Validation** window after verifying identifier `dev.posho.continuum.memoryvalidation` and its disposable database with the launch script. In Voice Mode press **Start recording**, respond to the native microphone confirmation, speak public test phrases in English and Spanish, and stop. Confirm editable dictation, approved submission, reply playback, denial and interruption with an actual microphone. Keep the normal application profile untouched.

Memory Validation 002 confirmed two backend reopen cycles, two native process restarts and one native persistence receipt in the isolated profile. Complete a supervised second-model comparison when memory headroom permits. Authenticated GitHub validation remains separately deferred to 0.9.1.

## 0.8.2 Lexicon, Presence & Reliability

The separate **Continuum Presence Validation** app is prepared for a supervised microphone check. The signed bundle identifier is `dev.posho.continuum.presencevalidation`. Only launch or resume that disposable profile for validation. The existing local Whisper file was verified again. When macOS resource admission allows Voice, use **Start recording**, respond to the native microphone confirmation and speak a harmless test phrase. Stop and verify the listening indicator, actual meter, editable transcript and unsent Chat draft. Cancellation, microphone denial and shutdown with an active capture require a separate physical check.

Native synthesis and the Qwen3.5 9B memory repeat remain deferred while macOS reports elevated pressure. No new download, settings change or shutdown of unrelated applications is required. [Native review](docs/NATIVE_RELIABILITY_082.md) · [Memory audit](docs/MEMORY_RELIABILITY_003.md)

## 0.8.3 Native Validation & Stability

The operator attempted Start recording. It stopped at the macOS memory-pressure safeguard before the app requested permission. A separate native playback preview met the same safeguard. The operator deferred hands-on microphone and playback validation until the application’s final validation. Resume in **Project Genesis — Final Validation (0.9.1)** once macOS admission permits voice. No user action is needed for 0.8.3.

Use the signed **Continuum Native Validation** application, identifier `dev.posho.continuum.nativevalidation`, for the physical microphone exercise. In Voice Settings enable Voice, choose English or Spanish, open Voice Mode in Chat, and choose **Start recording**. Respond to the macOS consent dialog and use the fictional phrases in the [validation protocol](docs/NATIVE_VALIDATION_083.md#deferred-microphone-protocol). Check the real meter, stop, edit the transcript, and leave it as an unsent draft. Denial and recovery, cancellation, and stopping the helper on quit each need a separate observation. The procedure runs only when the application's normal macOS resource admission allows it.


The Qwen3.5 9B memory repeat also needs normal memory pressure and enough headroom for the estimated model footprint. Preserve the existing 50-turn independent evaluation and run one model at a time. The current 15-case deterministic memory matrix stays separate from that provider evaluation.

## 0.9.0 Setup Wizard & User Experience

No user action is due for the verified setup flow, restored preferences or mode switching. Optional real Whisper transfer needs someone to review the publisher, license, size and digest and explicitly confirm the download from System Health. Live microphone consent and playback and authenticated GitHub remain deferred under their previous instructions. [Validation](docs/SETUP_VALIDATION_090.md)


## 0.9.1 Security, Compatibility & Final Validation

The operator deferred the microphone exercise. Reopen the signed **Continuum Final Validation** profile after the guarded identifier and path check. Use only public fictional phrases for microphone grant, denial and recovery, editable bilingual dictation, Voice-to-Chat and playback. Grant or deny microphone consent directly in macOS. A full spoken VoiceOver pass remains separate from keyboard and accessibility-tree checks.

Authenticated GitHub REST and MCP require a freshly authorized disposable repository and credentials restricted to read operations and their exact transport audience. Do not request, create or enter them before authorization. Public installation also needs authorized Developer ID signing and notarization. [Release readiness](docs/RELEASE_READINESS.md)

The complete end-to-end native Agent approval and guest flow, and compatibility on additional supported macOS versions, remain separate from the passing backend and existing guest regression scenarios.

## 0.9.2 Release Blocker Closure

The dedicated signed **Continuum Final Validation** window is prepared for hands-on voice testing. The recognizer is installed, macOS permission was undetermined, memory pressure was normal in the last test, and automatic sending and playback were off. The owner can perform grant and denial directly in macOS. Editable English and Spanish dictation, audible playback and spoken VoiceOver require observed operator evidence. [Native protocols](docs/RELEASE_BLOCKER_VALIDATION.md)

GitHub live validation remains blocked by authorization for a disposable repository and short-lived read-only credentials for each exact HTTPS audience. Use the application's secure credential dialog only after separate authorization. Distribution remains blocked by the absence of a valid Developer ID Application signing identity, a confirmed authorized Apple developer team and an authenticated notarytool profile. Authorize Apple submission separately and exercise the stapled candidate on a clean supported Mac. [Distribution requirements](docs/MACOS_DISTRIBUTION.md)

## 0.9.3 Final Validation & Release Preparation

Use the new signed **Continuum Release Validation** profile for physical voice and spoken VoiceOver. Voice Mode is prepared, microphone permission is undetermined and automatic sending is off. The operator verifies the audible and permission outcomes. An authorized Apple developer team must sign, authorize submission and validate the notarized installation. Live GitHub authorization remains optional, with no repository or credential designated. [Remaining human checks](FINAL_USER_VALIDATION_CHECKLIST.md)
