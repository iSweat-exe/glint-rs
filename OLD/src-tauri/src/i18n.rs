//! The few texts the Rust side shows (error messages the interface displays
//! as they come), in the interface's language.
//!
//! The front end decides the language (Settings, else Windows') and tells us
//! with `i18n_set_locale`; until then we use Windows' display language. The
//! list of languages matches src/i18n/locales.ts.

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Locale {
    En,
    Fr,
    De,
    Es,
    It,
}

const ALL: [Locale; 5] = [Locale::En, Locale::Fr, Locale::De, Locale::Es, Locale::It];

impl Locale {
    pub fn code(self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::Fr => "fr",
            Locale::De => "de",
            Locale::Es => "es",
            Locale::It => "it",
        }
    }

    /// "fr", "fr-CH", "de_AT"... -> the language, if Glint speaks it.
    pub fn parse(tag: &str) -> Option<Locale> {
        let primary = tag.split(['-', '_']).next()?.to_ascii_lowercase();
        ALL.into_iter().find(|l| l.code() == primary)
    }
}

/// 255: not set yet, fall back to Windows' language.
static CURRENT: AtomicU8 = AtomicU8::new(255);

/// Windows' display language (the user's UI language), English if Glint doesn't speak it.
pub fn system() -> Locale {
    // Primary language id in the low 10 bits of the LANGID (winnt.h LANG_*).
    let id = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() } & 0x3ff;
    match id {
        0x0c => Locale::Fr,
        0x07 => Locale::De,
        0x0a => Locale::Es,
        0x10 => Locale::It,
        _ => Locale::En,
    }
}

pub fn current() -> Locale {
    ALL.get(CURRENT.load(Ordering::Relaxed) as usize)
        .copied()
        .unwrap_or_else(system)
}

pub enum Msg<'a> {
    LocationOff,
    RadioRefused,
    ConfigTooLarge,
    ConfigExportTooLarge,
    HaUnreachable(&'a str),
    HaBadAnswer,
    HaTokenRefused,
    HaNotFound,
    HaRequestRefused,
    HaError(u16),
    HaNotHa,
    CantSwitch,
    HueBadAnswer,
    HuePairAgain,
    HueBusy,
    HueRefused(&'a str),
    HueError(u16),
    ClipCopyRefused,
    ClipDeleteRefused,
}

/// The message in the interface's language.
pub fn tr(m: Msg) -> String {
    tr_in(m, current())
}

fn tr_in(m: Msg, l: Locale) -> String {
    use Locale::*;
    match m {
        Msg::LocationOff => match l {
            En => "Location access is off for desktop apps (Settings › Privacy & security › Location)".into(),
            Fr => "L'accès à la localisation est désactivé pour les applications de bureau (Paramètres › Confidentialité et sécurité › Emplacement)".into(),
            De => "Der Standortzugriff ist für Desktop-Apps deaktiviert (Einstellungen › Datenschutz und Sicherheit › Standort)".into(),
            Es => "El acceso a la ubicación está desactivado para las aplicaciones de escritorio (Configuración › Privacidad y seguridad › Ubicación)".into(),
            It => "L'accesso alla posizione è disattivato per le app desktop (Impostazioni › Privacy e sicurezza › Posizione)".into(),
        },
        Msg::RadioRefused => match l {
            En => "Windows refused to change this radio (check Settings > Privacy > Radios)".into(),
            Fr => "Windows a refusé de modifier cette radio (vérifiez Paramètres > Confidentialité > Radios)".into(),
            De => "Windows hat das Ändern dieses Funkmoduls abgelehnt (prüfe Einstellungen > Datenschutz > Funkempfang)".into(),
            Es => "Windows se negó a cambiar esta radio (revisa Configuración > Privacidad > Radios)".into(),
            It => "Windows ha rifiutato di modificare questa radio (controlla Impostazioni > Privacy > Segnali radio)".into(),
        },
        Msg::ConfigTooLarge => match l {
            En => "This file is larger than 1 MB, so it isn't a Glint configuration.".into(),
            Fr => "Ce fichier dépasse 1 Mo, ce n'est donc pas une configuration Glint.".into(),
            De => "Diese Datei ist größer als 1 MB und daher keine Glint-Konfiguration.".into(),
            Es => "Este archivo supera 1 MB, así que no es una configuración de Glint.".into(),
            It => "Questo file supera 1 MB, quindi non è una configurazione di Glint.".into(),
        },
        Msg::ConfigExportTooLarge => match l {
            En => "The configuration is too large to export.".into(),
            Fr => "La configuration est trop volumineuse pour être exportée.".into(),
            De => "Die Konfiguration ist zu groß zum Exportieren.".into(),
            Es => "La configuración es demasiado grande para exportarla.".into(),
            It => "La configurazione è troppo grande per essere esportata.".into(),
        },
        Msg::HaUnreachable(e) => match l {
            En => format!("Can't reach Home Assistant ({e})"),
            Fr => format!("Impossible de joindre Home Assistant ({e})"),
            De => format!("Home Assistant ist nicht erreichbar ({e})"),
            Es => format!("No se puede conectar con Home Assistant ({e})"),
            It => format!("Impossibile raggiungere Home Assistant ({e})"),
        },
        Msg::HaBadAnswer => match l {
            En => "Home Assistant sent an answer Glint doesn't understand".into(),
            Fr => "Home Assistant a envoyé une réponse que Glint ne comprend pas".into(),
            De => "Home Assistant hat eine Antwort geschickt, die Glint nicht versteht".into(),
            Es => "Home Assistant envió una respuesta que Glint no entiende".into(),
            It => "Home Assistant ha inviato una risposta che Glint non capisce".into(),
        },
        Msg::HaTokenRefused => match l {
            En => "Home Assistant refused the token. Create a new long-lived access token in your profile.".into(),
            Fr => "Home Assistant a refusé le jeton. Créez un nouveau jeton d'accès longue durée dans votre profil.".into(),
            De => "Home Assistant hat das Token abgelehnt. Erstelle in deinem Profil ein neues langlebiges Zugriffstoken.".into(),
            Es => "Home Assistant rechazó el token. Crea un nuevo token de acceso de larga duración en tu perfil.".into(),
            It => "Home Assistant ha rifiutato il token. Crea un nuovo token di accesso a lunga durata nel tuo profilo.".into(),
        },
        Msg::HaNotFound => match l {
            En => "Not found. Is this the Home Assistant address, and is the device still there?".into(),
            Fr => "Introuvable. Est-ce bien l'adresse de Home Assistant, et l'appareil existe-t-il toujours ?".into(),
            De => "Nicht gefunden. Ist das die Adresse von Home Assistant, und gibt es das Gerät noch?".into(),
            Es => "No encontrado. ¿Es esta la dirección de Home Assistant y sigue existiendo el dispositivo?".into(),
            It => "Non trovato. È questo l'indirizzo di Home Assistant, e il dispositivo esiste ancora?".into(),
        },
        Msg::HaRequestRefused => match l {
            En => "Home Assistant refused the request".into(),
            Fr => "Home Assistant a refusé la requête".into(),
            De => "Home Assistant hat die Anfrage abgelehnt".into(),
            Es => "Home Assistant rechazó la solicitud".into(),
            It => "Home Assistant ha rifiutato la richiesta".into(),
        },
        Msg::HaError(s) => match l {
            En => format!("Home Assistant answered with error {s}"),
            Fr => format!("Home Assistant a répondu par l'erreur {s}"),
            De => format!("Home Assistant hat mit Fehler {s} geantwortet"),
            Es => format!("Home Assistant respondió con el error {s}"),
            It => format!("Home Assistant ha risposto con l'errore {s}"),
        },
        Msg::HaNotHa => match l {
            En => "This address doesn't look like Home Assistant".into(),
            Fr => "Cette adresse ne ressemble pas à Home Assistant".into(),
            De => "Diese Adresse sieht nicht nach Home Assistant aus".into(),
            Es => "Esta dirección no parece de Home Assistant".into(),
            It => "Questo indirizzo non sembra Home Assistant".into(),
        },
        Msg::CantSwitch => match l {
            En => "This device can't be switched".into(),
            Fr => "Cet appareil ne peut pas être allumé ni éteint".into(),
            De => "Dieses Gerät lässt sich nicht schalten".into(),
            Es => "Este dispositivo no se puede encender ni apagar".into(),
            It => "Questo dispositivo non si può accendere né spegnere".into(),
        },
        Msg::HueBadAnswer => match l {
            En => "The bridge sent an answer Glint doesn't understand".into(),
            Fr => "Le pont a envoyé une réponse que Glint ne comprend pas".into(),
            De => "Die Bridge hat eine Antwort geschickt, die Glint nicht versteht".into(),
            Es => "El puente envió una respuesta que Glint no entiende".into(),
            It => "Il bridge ha inviato una risposta che Glint non capisce".into(),
        },
        Msg::HuePairAgain => match l {
            En => "The bridge doesn't know Glint anymore. Pair it again.".into(),
            Fr => "Le pont ne reconnaît plus Glint. Associez-le à nouveau.".into(),
            De => "Die Bridge kennt Glint nicht mehr. Kopple sie erneut.".into(),
            Es => "El puente ya no reconoce Glint. Vuelve a emparejarlo.".into(),
            It => "Il bridge non riconosce più Glint. Associalo di nuovo.".into(),
        },
        Msg::HueBusy => match l {
            En => "The bridge is busy, Glint will try again".into(),
            Fr => "Le pont est occupé, Glint va réessayer".into(),
            De => "Die Bridge ist beschäftigt, Glint versucht es erneut".into(),
            Es => "El puente está ocupado, Glint lo volverá a intentar".into(),
            It => "Il bridge è occupato, Glint riproverà".into(),
        },
        Msg::HueRefused(d) => match l {
            En => format!("The bridge refused: {d}"),
            Fr => format!("Le pont a refusé : {d}"),
            De => format!("Die Bridge hat abgelehnt: {d}"),
            Es => format!("El puente lo rechazó: {d}"),
            It => format!("Il bridge ha rifiutato: {d}"),
        },
        Msg::HueError(s) => match l {
            En => format!("The bridge answered with error {s}"),
            Fr => format!("Le pont a répondu par l'erreur {s}"),
            De => format!("Die Bridge hat mit Fehler {s} geantwortet"),
            Es => format!("El puente respondió con el error {s}"),
            It => format!("Il bridge ha risposto con l'errore {s}"),
        },
        Msg::ClipCopyRefused => match l {
            En => "Windows refused to copy this item".into(),
            Fr => "Windows a refusé de copier cet élément".into(),
            De => "Windows hat das Kopieren dieses Elements abgelehnt".into(),
            Es => "Windows se negó a copiar este elemento".into(),
            It => "Windows ha rifiutato di copiare questo elemento".into(),
        },
        Msg::ClipDeleteRefused => match l {
            En => "Windows refused to delete this item".into(),
            Fr => "Windows a refusé de supprimer cet élément".into(),
            De => "Windows hat das Löschen dieses Elements abgelehnt".into(),
            Es => "Windows se negó a eliminar este elemento".into(),
            It => "Windows ha rifiutato di eliminare questo elemento".into(),
        },
    }
}

/// Windows' display language, for the interface's "Same as Windows" choice.
#[tauri::command]
pub fn i18n_system_locale() -> String {
    system().code().to_string()
}

/// The language the interface shows; our messages follow it.
#[tauri::command]
pub fn i18n_set_locale(locale: String) {
    if let Some(l) = Locale::parse(&locale) {
        let i = ALL.iter().position(|x| *x == l).unwrap_or(0);
        CURRENT.store(i as u8, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tags() {
        assert_eq!(Locale::parse("fr-CH"), Some(Locale::Fr));
        assert_eq!(Locale::parse("de_AT"), Some(Locale::De));
        assert_eq!(Locale::parse("IT"), Some(Locale::It));
        assert_eq!(Locale::parse("pt-BR"), None);
    }

    #[test]
    fn every_message_in_every_language() {
        for l in ALL {
            let all = [
                Msg::LocationOff,
                Msg::RadioRefused,
                Msg::ConfigTooLarge,
                Msg::ConfigExportTooLarge,
                Msg::HaUnreachable("x"),
                Msg::HaBadAnswer,
                Msg::HaTokenRefused,
                Msg::HaNotFound,
                Msg::HaRequestRefused,
                Msg::HaError(500),
                Msg::HaNotHa,
                Msg::CantSwitch,
                Msg::HueBadAnswer,
                Msg::HuePairAgain,
                Msg::HueBusy,
                Msg::HueRefused("x"),
                Msg::HueError(500),
                Msg::ClipCopyRefused,
                Msg::ClipDeleteRefused,
            ];
            for m in all {
                assert!(!tr_in(m, l).is_empty());
            }
        }
    }

    #[test]
    fn set_locale_switches_messages() {
        i18n_set_locale("de".into());
        assert_eq!(current(), Locale::De);
        assert!(tr(Msg::RadioRefused).starts_with("Windows hat"));
        i18n_set_locale("xx".into());
        assert_eq!(current(), Locale::De);
    }
}
