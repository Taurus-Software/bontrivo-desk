# ToastMe Desk (macOS, DMG)

ToastMe Desk basiert auf RustDesk 1.5.0 (AGPL-3.0) und ist auf reines Ansehen beschränkt. Es wird als signierte, notarisierte DMG über https://toastme.hafenwind.media/download/ verteilt.

## Unterschiede zu RustDesk

- **Name und Bundle:** `ToastMe.app` mit Bundle-ID `media.hafenwind.toastme.desk` und URL-Schema `toastme://`.
- **Nur Ansehen:** Eingaben, Zwischenablage, Dateiübertragung, Terminal und Audio werden in `src/toastme.rs` blockiert (`is_incoming_message_allowed`, `is_login_allowed`). Die Flutter-Oberfläche blendet die Steuerungselemente über `kToastMeViewOnly` aus.
- **Kein festes Passwort:** Jede Verbindung muss auf dem teilenden Mac angenommen werden (`approve-mode = click`).
- **Gestaltung:** Farben nach Hafenwind/ToastMe-CD (Navy, Hafenwind-Blau, Gold-Ink für die ID, Teal für Status), App-, Tray- und In-App-Icon, DMG-Hintergrund (`res/dmg/`, Quelle `background.html`).
- **Build:** Der Workflow `.github/workflows/toastme-desk-macos.yml` signiert mit Developer ID, notarisiert und staplet.
- **Server:** Es werden die öffentlichen RustDesk-Rendezvous-Server genutzt.

## GitHub-Secrets für Signatur und Notarisierung

| Secret | Inhalt |
|---|---|
| `MACOS_CERTIFICATE_P12` | `base64 -i DeveloperID.p12`. Zertifikat „Developer ID Application“ mit privatem Schlüssel aus der Schlüsselbundverwaltung |
| `MACOS_CERTIFICATE_PASSWORD` | Passwort, das beim Export der .p12 vergeben wurde |
| `APPLE_API_KEY_P8` | `base64 -i AuthKey_XXXXXXXXXX.p8`. App Store Connect → Benutzer und Zugriff → Integrationen → Team-Schlüssel, Rolle „Developer“ |
| `APPLE_API_KEY_ID` | Schlüssel-ID (10 Zeichen) |
| `APPLE_API_ISSUER_ID` | Aussteller-ID (UUID) auf derselben Seite |

Ohne Secrets baut der Workflow ad-hoc signiert. macOS warnt dann beim Öffnen. Eine solche DMG nicht auf die Download-Seite stellen, denn dort steht „signiert und von Apple geprüft“.

## Veröffentlichen

Laden Sie das Artefakt `toastme-desk-macos-arm64` aus dem Workflow-Lauf herunter. Legen Sie dann `ToastMe-1.5.0-arm64.dmg` und `ToastMe-1.5.0-arm64.dmg.sha256` auf dem Server nach `/var/www/toastme/download/`. Die Download-Seite schaltet den Button automatisch frei und zeigt die Prüfsumme.

Ändert sich der Quelltext, muss `download/source/ToastMe-Desk-<version>-source.tar.gz` neu erzeugt werden. Das verlangt die AGPL.
