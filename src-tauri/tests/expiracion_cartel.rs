//! Que vencer el cartel no le diga a la aplicación que la notificación se fue.
//!
//! El servidor anuncia la capacidad `persistence`: al vencer el cartel la
//! notificación sigue en el centro. Si la tarea de expiración emitía
//! `NotificationClosed(id, 1)` por D-Bus, libnotify y compañía liberaban la
//! notificación y soltaban sus acciones, y accionar después desde el centro
//! emitía `ActionInvoked` sobre un id que nadie seguía: el clic no hacía nada.
//!
//! Es una guarda de fuente: levantar `NotificationServer` pide un `AppHandle`
//! de Tauri real (webview y display), que no existe en el CI. Lo que sí se
//! puede impedir es que la tarea de expiración vuelva a emitir el cierre.

const SERVER: &str = include_str!("../src/server.rs");

/// Cuerpo del `tokio::spawn` de auto-expiración, sin comentarios (explican
/// justo lo que está prohibido y lo nombran).
fn tarea_de_expiracion() -> String {
    let desde = SERVER
        .find("tokio::time::sleep(std::time::Duration::from_millis(ms))")
        .expect("falta la tarea de auto-expiración");
    let cuerpo = &SERVER[desde..];
    let hasta = cuerpo
        .find("\n            });")
        .expect("no se encontró el fin de la tarea de expiración");
    cuerpo[..hasta]
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn vencer_el_cartel_no_emite_notification_closed_por_el_bus() {
    let tarea = tarea_de_expiracion();
    assert!(
        !tarea.contains("emit_closed"),
        "la expiración del cartel volvió a emitir `NotificationClosed` por \
         D-Bus: la aplicación libera la notificación y suelta sus acciones, y \
         el clic en el centro no hace nada. El cierre por D-Bus va sólo al \
         accionar (`emit_dismissed`) o con `CloseNotification`."
    );
}

#[test]
fn vencer_el_cartel_sigue_escondiendolo() {
    let tarea = tarea_de_expiracion();
    assert!(
        tarea.contains("drop_pending(id)"),
        "debe sacarlo de la cola"
    );
    assert!(
        tarea.contains("notification://close"),
        "debe avisar a la interfaz que quite el cartel"
    );
}
