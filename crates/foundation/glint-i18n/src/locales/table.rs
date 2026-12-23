// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! German, Spanish and Italian of the texts written at the spot, by their
//! English (sorted by
//! English for `pick`'s binary search).

pub(crate) static TABLE: &[(&str, [&str; 3])] = &[
    (
        " · Saver on",
        [
            " · Energiesparen an",
            " · Ahorro de batería activado",
            " · Risparmio attivo",
        ],
    ),
    (" · saved", [" · gespeichert", " · guardada", " · salvata"]),
    (
        "1.1.1.1 (internet)",
        [
            "1.1.1.1 (Internet)",
            "1.1.1.1 (internet)",
            "1.1.1.1 (internet)",
        ],
    ),
    ("12-hour", ["12 Stunden", "12 horas", "12 ore"]),
    ("24 hours", ["24 Stunden", "24 horas", "24 ore"]),
    ("24-hour", ["24 Stunden", "24 horas", "24 ore"]),
    ("30 days", ["30 Tage", "30 días", "30 giorni"]),
    (
        "32 characters",
        ["32 Zeichen", "32 caracteres", "32 caratteri"],
    ),
    ("7 days", ["7 Tage", "7 días", "7 giorni"]),
    (
        "7656119… or your profile link",
        [
            "7656119… oder dein Profillink",
            "7656119… o tu enlace de perfil",
            "7656119… o il tuo link al profilo",
        ],
    ),
    ("@yourchannel", ["@deinkanal", "@tucanal", "@iltuocanale"]),
    (
        "A bar at the top of the screen, as macOS has one.",
        [
            "Eine Leiste am oberen Bildschirmrand wie bei macOS.",
            "Una barra en la parte superior de la pantalla, como en macOS.",
            "Una barra in cima allo schermo, come su macOS.",
        ],
    ),
    (
        "A call's two buttons for every app at once: mute your microphone, and mute the sound.",
        [
            "Die zwei Tasten eines Anrufs für alle Apps zugleich: Mikrofon stumm und Ton stumm.",
            "Los dos botones de una llamada para todas las apps a la vez: silenciar el micrófono y silenciar el sonido.",
            "I due pulsanti di una chiamata per tutte le app insieme: disattiva il microfono e disattiva l'audio.",
        ],
    ),
    (
        "A car's fuel gauge, E to F, for your battery.",
        [
            "Eine Tankanzeige wie im Auto, von E bis F, für deinen Akku.",
            "Un indicador de combustible de coche, de E a F, para tu batería.",
            "Un indicatore del carburante, da E a F, per la tua batteria.",
        ],
    ),
    (
        "A coin's price, its change over 24 hours and the day's line, from Binance.",
        [
            "Der Kurs einer Kryptowährung, die Veränderung über 24 Stunden und der Tagesverlauf, von Binance.",
            "El precio de una criptomoneda, su variación en 24 horas y la curva del día, desde Binance.",
            "Il prezzo di una criptovaluta, la variazione in 24 ore e la curva del giorno, da Binance.",
        ],
    ),
    (
        "A countdown that starts in one click.",
        [
            "Ein Countdown, der mit einem Klick startet.",
            "Una cuenta atrás que empieza con un clic.",
            "Un conto alla rovescia che parte con un clic.",
        ],
    ),
    (
        "A dot-matrix battery: the number and the charge in dots.",
        [
            "Ein Punktmatrix-Akku: Zahl und Ladung in Punkten.",
            "Una batería de matriz de puntos: el número y la carga en puntos.",
            "Una batteria a matrice di punti: il numero e la carica in punti.",
        ],
    ),
    (
        "A file already has this name.",
        [
            "Eine Datei trägt bereits diesen Namen.",
            "Ya hay un archivo con este nombre.",
            "Un file ha già questo nome.",
        ],
    ),
    (
        "A glass dock for Windows 11: your apps, widgets and panels in a bar that floats over the desktop.",
        [
            "Ein Glas-Dock für Windows 11: Deine Apps, Widgets und Panels in einer Leiste, die über dem Desktop schwebt.",
            "Un dock de cristal para Windows 11: tus aplicaciones, widgets y paneles en una barra que flota sobre el escritorio.",
            "Un dock di vetro per Windows 11: le tue app, i widget e i pannelli in una barra che fluttua sul desktop.",
        ],
    ),
    (
        "A slider for the display's brightness.",
        [
            "Ein Schieberegler für die Bildschirmhelligkeit.",
            "Un control deslizante para el brillo de la pantalla.",
            "Un cursore per la luminosità dello schermo.",
        ],
    ),
    (
        "A user access token with the user.info.stats scope (TikTok for Developers).",
        [
            "Ein Benutzer-Zugriffstoken mit dem Scope user.info.stats (TikTok for Developers).",
            "Un token de acceso de usuario con el ámbito user.info.stats (TikTok for Developers).",
            "Un token di accesso utente con l'ambito user.info.stats (TikTok for Developers).",
        ],
    ),
    ("AI Limits", ["KI-Limits", "Límites de IA", "Limiti IA"]),
    ("AI usage", ["KI-Nutzung", "Uso de IA", "Uso IA"]),
    (
        "API bearer token",
        [
            "API-Bearer-Token",
            "Token bearer de la API",
            "Token bearer dell'API",
        ],
    ),
    ("API key", ["API-Schlüssel", "Clave de API", "Chiave API"]),
    (
        "Access token",
        ["Zugriffstoken", "Token de acceso", "Token di accesso"],
    ),
    (
        "Account details are shared by every {} widget.",
        [
            "Kontodaten werden von allen {}-Widgets geteilt.",
            "Los datos de la cuenta se comparten con todos los widgets de {}.",
            "I dati dell'account sono condivisi da tutti i widget {}.",
        ],
    ),
    (
        "Add a to-do",
        [
            "Aufgabe hinzufügen",
            "Añadir una tarea",
            "Aggiungi un'attività",
        ],
    ),
    (
        "Add a token in settings",
        [
            "Füge ein Token in den Einstellungen hinzu",
            "Añade un token en la configuración",
            "Aggiungi un token nelle impostazioni",
        ],
    ),
    (
        "Add a widget…",
        [
            "Widget hinzufügen…",
            "Añadir un widget…",
            "Aggiungi un widget…",
        ],
    ),
    (
        "Add an iCal link in the calendar panel",
        [
            "Füge im Kalender-Panel einen iCal-Link hinzu",
            "Añade un enlace iCal en el panel del calendario",
            "Aggiungi un link iCal nel pannello del calendario",
        ],
    ),
    (
        "Add widgets…",
        ["Widgets hinzufügen…", "Añadir widgets…", "Aggiungi widget…"],
    ),
    (
        "Add your SteamID64 in settings",
        [
            "Trage deine SteamID64 in den Einstellungen ein",
            "Añade tu SteamID64 en los ajustes",
            "Aggiungi il tuo SteamID64 nelle impostazioni",
        ],
    ),
    (
        "Add your channel in settings",
        [
            "Füge deinen Kanal in den Einstellungen hinzu",
            "Añade tu canal en la configuración",
            "Aggiungi il tuo canale nelle impostazioni",
        ],
    ),
    (
        "Add your key in settings",
        [
            "Füge deinen Schlüssel in den Einstellungen hinzu",
            "Añade tu clave en la configuración",
            "Aggiungi la tua chiave nelle impostazioni",
        ],
    ),
    (
        "Add your osu! user name in settings",
        [
            "Füge deinen osu!-Benutzernamen in den Einstellungen hinzu",
            "Añade tu nombre de usuario de osu! en la configuración",
            "Aggiungi il tuo nome utente osu! nelle impostazioni",
        ],
    ),
    (
        "Add your project in settings",
        [
            "Füge dein Projekt in den Einstellungen hinzu",
            "Añade tu proyecto en la configuración",
            "Aggiungi il tuo progetto nelle impostazioni",
        ],
    ),
    (
        "Add your site in settings",
        [
            "Füge deine Website in den Einstellungen hinzu",
            "Añade tu sitio en la configuración",
            "Aggiungi il tuo sito nelle impostazioni",
        ],
    ),
    ("All day", ["Ganztägig", "Todo el día", "Tutto il giorno"]),
    ("All done", ["Alles erledigt", "Todo hecho", "Tutto fatto"]),
    (
        "All events",
        ["Alle Ereignisse", "Todos los eventos", "Tutti gli eventi"],
    ),
    (
        "All time",
        ["Gesamter Zeitraum", "Desde el principio", "Dall'inizio"],
    ),
    (
        "Also delete my settings",
        [
            "Auch meine Einstellungen löschen",
            "Eliminar también mis ajustes",
            "Elimina anche le mie impostazioni",
        ],
    ),
    (
        "An Instagram API (Graph) user token for a professional account.",
        [
            "Ein Benutzertoken der Instagram API (Graph) für ein professionelles Konto.",
            "Un token de usuario de la API de Instagram (Graph) para una cuenta profesional.",
            "Un token utente dell'API di Instagram (Graph) per un account professionale.",
        ],
    ),
    (
        "An energy core with twelve cells lit to the charge.",
        [
            "Ein Energiekern mit zwölf Zellen, die je nach Ladung leuchten.",
            "Un núcleo de energía con doce celdas encendidas según la carga.",
            "Un nucleo di energia con dodici celle accese in base alla carica.",
        ],
    ),
    (
        "Another program is using this file. Restart your PC, then try again.",
        [
            "Ein anderes Programm verwendet diese Datei. Starte den PC neu und versuche es erneut.",
            "Otro programa está usando este archivo. Reinicia el PC y vuelve a intentarlo.",
            "Un altro programma sta usando questo file. Riavvia il PC e riprova.",
        ],
    ),
    (
        "Anthropic is limiting usage checks right now. Glint tries again in 10 minutes; the widgets show Claude Code's last reading meanwhile.",
        [
            "Anthropic begrenzt die Nutzungsabfragen gerade. Glint versucht es in 10 Minuten erneut; die Widgets zeigen bis dahin den letzten Stand von Claude Code.",
            "Anthropic está limitando las comprobaciones de uso en este momento. Glint lo volverá a intentar en 10 minutos; mientras tanto, los widgets muestran la última lectura de Claude Code.",
            "Anthropic sta limitando i controlli di utilizzo in questo momento. Glint riprova tra 10 minuti; nel frattempo i widget mostrano l'ultima lettura di Claude Code.",
        ],
    ),
    (
        "Anthropic refused the sign-in. Renew it in Claude Code.",
        [
            "Anthropic hat die Anmeldung abgelehnt. Erneuere sie in Claude Code.",
            "Anthropic rechazó el inicio de sesión. Renuévalo en Claude Code.",
            "Anthropic ha rifiutato l'accesso. Rinnovalo in Claude Code.",
        ],
    ),
    (
        "Any domain name works on Steam's form. Sent only to api.steampowered.com, with your SteamID.",
        [
            "Im Steam-Formular funktioniert jeder Domainname. Der Schlüssel wird nur an api.steampowered.com gesendet, zusammen mit deiner SteamID.",
            "En el formulario de Steam vale cualquier nombre de dominio. Solo se envía a api.steampowered.com, junto con tu SteamID.",
            "Nel modulo di Steam va bene qualsiasi nome di dominio. Viene inviata solo a api.steampowered.com, insieme al tuo SteamID.",
        ],
    ),
    (
        "App Started (empty: all)",
        [
            "App Started (leer: alle)",
            "App Started (vacío: todos)",
            "App Started (vuoto: tutti)",
        ],
    ),
    ("App Usage", ["App-Nutzung", "Uso de apps", "Utilizzo app"]),
    ("Apr", ["Apr", "abr", "apr"]),
    (
        "Audio Output",
        ["Audioausgabe", "Salida de audio", "Uscita audio"],
    ),
    ("Aug", ["Aug", "ago", "ago"]),
    ("Automatic", ["Automatisch", "Automático", "Automatico"]),
    ("Average", ["Durchschnitt", "Media", "Media"]),
    ("Away", ["Abwesend", "Ausente", "Assente"]),
    ("Back", ["Zurück", "Atrás", "Indietro"]),
    ("Battery", ["Akku", "Batería", "Batteria"]),
    (
        "Battery Core",
        ["Akku-Kern", "Núcleo de batería", "Nucleo batteria"],
    ),
    (
        "Battery Dots",
        ["Akku-Punkte", "Batería de puntos", "Batteria a punti"],
    ),
    (
        "Battery Gauge",
        [
            "Akku-Tankanzeige",
            "Indicador de batería",
            "Indicatore batteria",
        ],
    ),
    (
        "Battery Ring",
        ["Akku-Ring", "Anillo de batería", "Anello batteria"],
    ),
    (
        "Battery of your connected headphones, mouse, keyboard and controllers.",
        [
            "Akkustand deiner verbundenen Kopfhörer, Maus, Tastatur und Controller.",
            "Batería de tus auriculares, ratón, teclado y mandos conectados.",
            "Batteria di cuffie, mouse, tastiera e controller connessi.",
        ],
    ),
    ("Bear", ["Bär", "Oso", "Orso"]),
    ("Bedroom", ["Schlafzimmer", "Dormitorio", "Camera da letto"]),
    (
        "Bing's picture of the day on your desktop; click to pick from the last eight days. Compatible with Wallpaper Engine: shows its wallpaper while it runs.",
        [
            "Bings Bild des Tages auf deinem Desktop; klicke, um aus den letzten acht Tagen zu wählen. Kompatibel mit Wallpaper Engine: zeigt dessen Hintergrund, solange es läuft.",
            "La imagen del día de Bing en tu escritorio; haz clic para elegir entre los últimos ocho días. Compatible con Wallpaper Engine: muestra su fondo mientras se ejecuta.",
            "L'immagine del giorno di Bing sul desktop; fai clic per scegliere tra gli ultimi otto giorni. Compatibile con Wallpaper Engine: mostra il suo sfondo mentre è in esecuzione.",
        ],
    ),
    ("Blank text", ["Leerer Text", "Texto vacío", "Testo vuoto"]),
    (
        "Bluetooth Devices",
        [
            "Bluetooth-Geräte",
            "Dispositivos Bluetooth",
            "Dispositivi Bluetooth",
        ],
    ),
    ("Break", ["Pause", "Pausa", "Pausa"]),
    ("Breakdown", ["Aufteilung", "Desglose", "Ripartizione"]),
    ("Brightness", ["Helligkeit", "Brillo", "Luminosità"]),
    ("Browse…", ["Durchsuchen …", "Examinar…", "Sfoglia…"]),
    ("Busy", ["Beschäftigt", "Ocupado", "Occupato"]),
    (
        "Buy milk\nCall Sam",
        [
            "Milch kaufen\nSam anrufen",
            "Comprar leche\nLlamar a Sam",
            "Comprare il latte\nChiamare Sam",
        ],
    ),
    (
        "CPU temperature as a gauge, with CPU and memory load beside it.",
        [
            "Die CPU-Temperatur als Anzeige, daneben CPU- und Speicherauslastung.",
            "La temperatura de la CPU como indicador, con la carga de CPU y memoria al lado.",
            "La temperatura della CPU come indicatore, con il carico di CPU e memoria accanto.",
        ],
    ),
    ("Calendar", ["Kalender", "Calendario", "Calendario"]),
    (
        "Can't reach {} · retrying",
        [
            "{} nicht erreichbar · neuer Versuch",
            "No se puede conectar con {} · reintentando",
            "Impossibile raggiungere {} · nuovo tentativo",
        ],
    ),
    ("Cancel", ["Abbrechen", "Cancelar", "Annulla"]),
    (
        "Capture the screen, a window or a region.",
        [
            "Den Bildschirm, ein Fenster oder einen Bereich aufnehmen.",
            "Captura la pantalla, una ventana o una región.",
            "Cattura lo schermo, una finestra o un'area.",
        ],
    ),
    ("Change", ["Veränderung", "Variación", "Variazione"]),
    (
        "Change folder",
        ["Ordner ändern", "Cambiar carpeta", "Cambia cartella"],
    ),
    (
        "Channel handle",
        [
            "Kanal-Handle",
            "Identificador del canal",
            "Handle del canale",
        ],
    ),
    (
        "Charge level with a liquid fill, from the system provider.",
        [
            "Ladestand mit flüssiger Füllung, vom Systemanbieter.",
            "Nivel de carga con un relleno líquido, del proveedor del sistema.",
            "Livello di carica con un riempimento liquido, dal fornitore di sistema.",
        ],
    ),
    ("Charging", ["Wird geladen", "Cargando", "In carica"]),
    (
        "Check the host",
        ["Host prüfen", "Revisa el host", "Controlla l'host"],
    ),
    (
        "Check your {} key in settings",
        [
            "Prüfe deinen {}-Schlüssel in den Einstellungen",
            "Revisa tu clave de {} en la configuración",
            "Controlla la chiave {} nelle impostazioni",
        ],
    ),
    (
        "Choose a city",
        ["Stadt wählen", "Elige una ciudad", "Scegli una città"],
    ),
    (
        "Choose a folder, not the root of a disk.",
        [
            "Wähle einen Ordner, nicht das Stammverzeichnis eines Laufwerks.",
            "Elige una carpeta, no la raíz de un disco.",
            "Scegli una cartella, non la radice di un disco.",
        ],
    ),
    (
        "Choose your city in the dock's weather widget.",
        [
            "Wähle deine Stadt im Wetter-Widget des Docks.",
            "Elige tu ciudad en el widget del tiempo del dock.",
            "Scegli la tua città nel widget meteo del dock.",
        ],
    ),
    (
        "City, temperature, condition and today's range.",
        [
            "Stadt, Temperatur, Wetterlage und heutige Spanne.",
            "Ciudad, temperatura, estado del cielo y rango de hoy.",
            "Città, temperatura, condizioni e minima e massima di oggi.",
        ],
    ),
    (
        "Claude API Cost",
        [
            "Claude-API-Kosten",
            "Coste de la API de Claude",
            "Costo API di Claude",
        ],
    ),
    (
        "Claude Code not found",
        [
            "Claude Code nicht gefunden",
            "No se encuentra Claude Code",
            "Claude Code non trovato",
        ],
    ),
    (
        "Claude Code tokens: current 5-hour session, last 7 days, most used model. Read from local logs.",
        [
            "Claude-Code-Tokens: aktuelle 5-Stunden-Sitzung, letzte 7 Tage, meistgenutztes Modell. Aus lokalen Protokollen gelesen.",
            "Tokens de Claude Code: sesión de 5 horas actual, últimos 7 días, modelo más usado. Leído de los registros locales.",
            "Token di Claude Code: sessione di 5 ore in corso, ultimi 7 giorni, modello più usato. Letto dai log locali.",
        ],
    ),
    (
        "Claude Usage",
        ["Claude-Nutzung", "Uso de Claude", "Utilizzo di Claude"],
    ),
    (
        "Claude and ChatGPT/Codex plan limits side by side.",
        [
            "Die Tariflimits von Claude und ChatGPT/Codex nebeneinander.",
            "Los límites de los planes de Claude y ChatGPT/Codex, uno al lado del otro.",
            "I limiti dei piani Claude e ChatGPT/Codex fianco a fianco.",
        ],
    ),
    ("Clear", ["Klar", "Transparente", "Trasparente"]),
    (
        "Click the pencil to write",
        [
            "Klicke auf den Stift, um zu schreiben",
            "Haz clic en el lápiz para escribir",
            "Fai clic sulla matita per scrivere",
        ],
    ),
    (
        "Click to connect Home Assistant or Hue",
        [
            "Klicken, um Home Assistant oder Hue zu verbinden",
            "Haz clic para conectar Home Assistant o Hue",
            "Fai clic per collegare Home Assistant o Hue",
        ],
    ),
    (
        "Clicks from Google Search over the last 28 days and how they changed, from your own sign-in.",
        [
            "Klicks aus der Google-Suche der letzten 28 Tage und ihre Veränderung, mit deiner eigenen Anmeldung.",
            "Clics desde la Búsqueda de Google en los últimos 28 días y cómo han cambiado, con tu propio inicio de sesión.",
            "I clic dalla Ricerca Google negli ultimi 28 giorni e come sono cambiati, con il tuo accesso.",
        ],
    ),
    (
        "Clicks on your Dub links this week.",
        [
            "Klicks auf deine Dub-Links in dieser Woche.",
            "Clics en tus enlaces de Dub esta semana.",
            "I clic sui tuoi link Dub questa settimana.",
        ],
    ),
    ("Clipboard", ["Zwischenablage", "Portapapeles", "Appunti"]),
    (
        "Clipboard History",
        [
            "Zwischenablageverlauf",
            "Historial del Portapapeles",
            "Cronologia Appunti",
        ],
    ),
    (
        "Clock & Weather",
        ["Uhr und Wetter", "Reloj y tiempo", "Orologio e meteo"],
    ),
    ("Close", ["Schließen", "Cerrar", "Chiudi"]),
    ("Closed", ["Geschlossen", "Cerrado", "Chiuso"]),
    (
        "Closing Glint",
        ["Glint wird beendet", "Cerrando Glint", "Chiusura di Glint"],
    ),
    ("Cloudy", ["Bewölkt", "Nublado", "Nuvoloso"]),
    (
        "Codex Usage",
        ["Codex-Nutzung", "Uso de Codex", "Utilizzo di Codex"],
    ),
    (
        "Codex plan limits (used %, reset) from its local session logs.",
        [
            "Codex-Tariflimits (genutzte %, Zurücksetzung) aus den lokalen Sitzungsprotokollen.",
            "Límites del plan de Codex (% usado, reinicio) a partir de sus registros de sesión locales.",
            "Limiti del piano Codex (% usata, azzeramento) dai suoi log di sessione locali.",
        ],
    ),
    (
        "Coffee maker",
        ["Kaffeemaschine", "Cafetera", "Macchina del caffè"],
    ),
    ("Coming out", ["Einblenden", "Aparición", "Comparsa"]),
    ("Commands", ["Befehle", "Comandos", "Comandi"]),
    ("Compact", ["Kompakt", "Compacto", "Compatto"]),
    (
        "Condition icon and temperature.",
        [
            "Wettersymbol und Temperatur.",
            "Icono del estado del cielo y temperatura.",
            "Icona delle condizioni e temperatura.",
        ],
    ),
    ("Confirmation", ["Bestätigung", "Confirmación", "Conferma"]),
    (
        "Connect Claude in the AI widget to see its limits.",
        [
            "Verbinde Claude im KI-Widget, um seine Limits zu sehen.",
            "Conecta Claude en el widget de IA para ver sus límites.",
            "Collega Claude nel widget IA per vederne i limiti.",
        ],
    ),
    (
        "Connect Home Assistant or Hue in the Home panel first.",
        [
            "Verbinde zuerst Home Assistant oder Hue im Home-Panel.",
            "Conecta primero Home Assistant o Hue en el panel Casa.",
            "Collega prima Home Assistant o Hue nel pannello Casa.",
        ],
    ),
    ("Connected", ["Verbunden", "Conectado", "Connesso"]),
    (
        "Copying files",
        [
            "Dateien werden kopiert",
            "Copiando archivos",
            "Copia dei file",
        ],
    ),
    (
        "Couldn't load the calendar",
        [
            "Kalender konnte nicht geladen werden",
            "No se pudo cargar el calendario",
            "Impossibile caricare il calendario",
        ],
    ),
    (
        "Couldn't reach Anthropic. Check your connection; Glint tries again every 2 minutes.",
        [
            "Anthropic ist nicht erreichbar. Prüfe deine Verbindung; Glint versucht es alle 2 Minuten erneut.",
            "No se pudo conectar con Anthropic. Revisa tu conexión; Glint lo volverá a intentar cada 2 minutos.",
            "Impossibile raggiungere Anthropic. Controlla la connessione; Glint riprova ogni 2 minuti.",
        ],
    ),
    ("Countries", ["Länder", "Países", "Paesi"]),
    (
        "Cover, title and a play/pause button.",
        [
            "Cover, Titel und eine Wiedergabe/Pause-Taste.",
            "Portada, título y un botón de reproducir/pausar.",
            "Copertina, titolo e un pulsante riproduci/pausa.",
        ],
    ),
    (
        "Cover, title and progress with pause and next.",
        [
            "Cover, Titel und Fortschritt mit Pause und Weiter.",
            "Portada, título y progreso con pausa y siguiente.",
            "Copertina, titolo e avanzamento con pausa e successivo.",
        ],
    ),
    (
        "Cover, title, artist, progress and playback controls.",
        [
            "Cover, Titel, Interpret, Fortschritt und Wiedergabesteuerung.",
            "Portada, título, artista, progreso y controles de reproducción.",
            "Copertina, titolo, artista, avanzamento e controlli di riproduzione.",
        ],
    ),
    ("Crypto", ["Krypto", "Cripto", "Cripto"]),
    (
        "Custom host",
        ["Eigener Host", "Host personalizado", "Host personalizzato"],
    ),
    ("Customize", ["Anpassen", "Personalizar", "Personalizza"]),
    (
        "DLL: the smoothest, loads a small library into other programs. Anti-cheat software and Windows antivirus may flag or block it. Standard: nothing is loaded elsewhere, but a short flash may show.",
        [
            "DLL: am flüssigsten, lädt eine kleine Bibliothek in andere Programme. Anti-Cheat-Software und der Windows-Virenschutz können sie melden oder blockieren. Standard: Nichts wird woanders geladen, ein kurzes Aufblitzen ist möglich.",
            "DLL: la opción más fluida; carga una pequeña biblioteca en otros programas. Los anticheat y el antivirus de Windows pueden marcarla o bloquearla. Estándar: no se carga nada fuera, pero puede verse un breve destello.",
            "DLL: il più fluido, carica una piccola libreria negli altri programmi. Gli anti-cheat e l’antivirus di Windows possono segnalarla o bloccarla. Standard: nulla viene caricato altrove, ma può apparire un breve lampo.",
        ],
    ),
    ("Dark", ["Dunkel", "Oscuro", "Scuro"]),
    (
        "Dark / Light Mode",
        [
            "Dunkel-/Hellmodus",
            "Modo oscuro / claro",
            "Modalità scura / chiara",
        ],
    ),
    (
        "DataFast Chart",
        [
            "DataFast-Diagramm",
            "Gráfico de DataFast",
            "Grafico DataFast",
        ],
    ),
    (
        "Day Progress",
        [
            "Tagesfortschritt",
            "Progreso del día",
            "Avanzamento del giorno",
        ],
    ),
    (
        "Day Timeline",
        ["Tagesverlauf", "Línea del día", "Linea della giornata"],
    ),
    ("Dec", ["Dez", "dic", "dic"]),
    (
        "Delay before hiding",
        [
            "Wartezeit vor dem Ausblenden",
            "Espera antes de ocultarse",
            "Attesa prima di nascondersi",
        ],
    ),
    (
        "Demonstration: nothing is written.",
        [
            "Demonstration: Es wird nichts geschrieben.",
            "Demostración: no se escribe nada.",
            "Dimostrazione: non viene scritto nulla.",
        ],
    ),
    (
        "Design review",
        [
            "Design-Review",
            "Revisión de diseño",
            "Revisione del design",
        ],
    ),
    ("Desk", ["Schreibtisch", "Escritorio", "Scrivania"]),
    (
        "Desktop shortcut",
        [
            "Desktop-Verknüpfung",
            "Acceso directo en el escritorio",
            "Collegamento sul desktop",
        ],
    ),
    ("Devices", ["Geräte", "Dispositivos", "Dispositivi"]),
    ("Disk {}", ["Laufwerk {}", "Disco {}", "Disco {}"]),
    (
        "Do Not Disturb",
        ["Nicht stören", "No molestar", "Non disturbare"],
    ),
    (
        "Dock speed",
        ["Tempo des Docks", "Velocidad del dock", "Velocità del dock"],
    ),
    ("Done", ["Fertig", "Listo", "Fine"]),
    (
        "Download and upload speed with a live chart.",
        [
            "Download- und Upload-Geschwindigkeit mit Live-Diagramm.",
            "Velocidad de descarga y subida con un gráfico en directo.",
            "Velocità di download e upload con un grafico in tempo reale.",
        ],
    ),
    ("Drizzle", ["Nieselregen", "Llovizna", "Pioviggine"]),
    (
        "Dub > Settings > API keys (read access to analytics).",
        [
            "Dub > Settings > API keys (Lesezugriff auf Analytics).",
            "Dub > Settings > API keys (acceso de lectura a la analítica).",
            "Dub > Settings > API keys (accesso in lettura alle analytics).",
        ],
    ),
    ("Duration", ["Dauer", "Duración", "Durata"]),
    ("EU Cloud", ["EU-Cloud", "Nube de la UE", "Cloud UE"]),
    ("Empty", ["Leer", "Vacía", "Vuoto"]),
    (
        "English (United States)",
        [
            "Deutsch (Deutschland)",
            "Español (España)",
            "Italiano (Italia)",
        ],
    ),
    (
        "Enter a folder.",
        [
            "Gib einen Ordner ein.",
            "Introduce una carpeta.",
            "Inserisci una cartella.",
        ],
    ),
    ("Event", ["Ereignis", "Evento", "Evento"]),
    (
        "Event (empty: all)",
        [
            "Ereignis (leer: alle)",
            "Evento (vacío: todos)",
            "Evento (vuoto: tutti)",
        ],
    ),
    ("Events", ["Termine", "Eventos", "Eventi"]),
    ("Extreme", ["Extrem", "Extremo", "Estremo"]),
    ("Fast", ["Schnell", "Rápido", "Veloce"]),
    ("Feb", ["Feb", "feb", "feb"]),
    ("Feels", ["Gefühlt", "Sensación", "Percepita"]),
    ("Feels like", ["Gefühlt", "Sensación térmica", "Percepita"]),
    (
        "Feels like, humidity, wind and UV index.",
        [
            "Gefühlte Temperatur, Luftfeuchtigkeit, Wind und UV-Index.",
            "Sensación térmica, humedad, viento e índice UV.",
            "Temperatura percepita, umidità, vento e indice UV.",
        ],
    ),
    (
        "File Explorer",
        ["Explorer", "Explorador de archivos", "Esplora file"],
    ),
    ("Files", ["Dateien", "Archivos", "File"]),
    ("Finish", ["Fertig", "Finalizar", "Fine"]),
    ("Focus", ["Fokus", "Concentración", "Concentrazione"]),
    (
        "Focus (min)",
        [
            "Fokus (Min.)",
            "Concentración (min)",
            "Concentrazione (min)",
        ],
    ),
    (
        "Focus Timer",
        [
            "Fokus-Timer",
            "Temporizador de concentración",
            "Timer concentrazione",
        ],
    ),
    (
        "Focus rounds and breaks you start and skip from the bar.",
        [
            "Fokusrunden und Pausen, die du in der Leiste startest und überspringst.",
            "Rondas de concentración y descansos que inicias y saltas desde la barra.",
            "Sessioni di concentrazione e pause che avvii e salti dalla barra.",
        ],
    ),
    ("Foggy", ["Nebel", "Niebla", "Nebbia"]),
    ("Folder", ["Ordner", "Carpeta", "Cartella"]),
    (
        "Followers on your Instagram account, with an official token.",
        [
            "Follower deines Instagram-Kontos, mit offiziellem Token.",
            "Seguidores de tu cuenta de Instagram, con un token oficial.",
            "I follower del tuo account Instagram, con un token ufficiale.",
        ],
    ),
    (
        "Followers on your TikTok profile.",
        [
            "Follower deines TikTok-Profils.",
            "Seguidores de tu perfil de TikTok.",
            "I follower del tuo profilo TikTok.",
        ],
    ),
    (
        "Followers on your X account.",
        [
            "Follower deines X-Kontos.",
            "Seguidores de tu cuenta de X.",
            "I follower del tuo account X.",
        ],
    ),
    (
        "Free space on your drive, with a usage bar.",
        [
            "Freier Platz auf deinem Laufwerk, mit Belegungsbalken.",
            "El espacio libre de tu unidad, con una barra de uso.",
            "Lo spazio libero sull'unità, con una barra di utilizzo.",
        ],
    ),
    ("Fri", ["Fr", "vie", "ven"]),
    ("Friends", ["Freunde", "Amigos", "Amici"]),
    (
        "Friends hidden",
        ["Freunde ausgeblendet", "Amigos ocultos", "Amici nascosti"],
    ),
    (
        "From the X developer portal (an app with read access).",
        [
            "Aus dem X-Entwicklerportal (eine App mit Lesezugriff).",
            "Desde el portal de desarrolladores de X (una app con acceso de lectura).",
            "Dal portale sviluppatori di X (un'app con accesso in lettura).",
        ],
    ),
    (
        "From the widget",
        ["Laut Widget", "Según el widget", "Dal widget"],
    ),
    (
        "Front door",
        ["Haustür", "Puerta de entrada", "Porta d'ingresso"],
    ),
    (
        "Game mode",
        ["Spielmodus", "Modo de juego", "Modalità di gioco"],
    ),
    (
        "Games hidden",
        ["Spiele ausgeblendet", "Juegos ocultos", "Giochi nascosti"],
    ),
    (
        "Games you played in the last two weeks (click one to start it) and friends online.",
        [
            "Spiele, die du in den letzten zwei Wochen gespielt hast (klicken zum Starten), und Freunde online.",
            "Juegos que jugaste en las últimas dos semanas (haz clic para iniciar uno) y amigos en línea.",
            "Giochi che hai giocato nelle ultime due settimane (clicca per avviarne uno) e amici online.",
        ],
    ),
    (
        "Genie effect",
        ["Dschinn-Effekt", "Efecto genio", "Effetto genio"],
    ),
    (
        "Genie method",
        [
            "Dschinn-Methode",
            "Método del efecto genio",
            "Metodo dell’effetto genio",
        ],
    ),
    (
        "Get a key on steamcommunity.com",
        [
            "Hol dir einen Schlüssel auf steamcommunity.com",
            "Consigue una clave en steamcommunity.com",
            "Ottieni una chiave su steamcommunity.com",
        ],
    ),
    (
        "GitHub Activity",
        ["GitHub-Aktivität", "Actividad de GitHub", "Attività GitHub"],
    ),
    (
        "GitHub Overview",
        ["GitHub-Übersicht", "Resumen de GitHub", "Panoramica GitHub"],
    ),
    (
        "GitHub user",
        ["GitHub-Benutzer", "Usuario de GitHub", "Utente GitHub"],
    ),
    (
        "Glint Settings…",
        [
            "Glint-Einstellungen…",
            "Ajustes de Glint…",
            "Impostazioni di Glint…",
        ],
    ),
    (
        "Glint is installed",
        [
            "Glint ist installiert",
            "Glint está instalado",
            "Glint è installato",
        ],
    ),
    (
        "Glint is there when you sign in",
        [
            "Glint ist da, wenn du dich anmeldest",
            "Glint está ahí cuando inicias sesión",
            "Glint è lì quando accedi",
        ],
    ),
    (
        "Glint is uninstalled",
        [
            "Glint wurde deinstalliert",
            "Glint se ha desinstalado",
            "Glint è stato disinstallato",
        ],
    ),
    (
        "Glint will be removed from this PC. Your settings stay, unless you choose otherwise.",
        [
            "Glint wird von diesem PC entfernt. Deine Einstellungen bleiben erhalten, sofern du nichts anderes wählst.",
            "Glint se quitará de este PC. Tus ajustes se conservan, salvo que elijas lo contrario.",
            "Glint verrà rimosso da questo PC. Le tue impostazioni restano, a meno che tu non scelga diversamente.",
        ],
    ),
    (
        "Global rank",
        ["Globaler Rang", "Ranking global", "Classifica globale"],
    ),
    ("Going away", ["Ausblenden", "Ocultación", "Scomparsa"]),
    (
        "Google Cloud console > APIs > YouTube Data API v3 > Credentials.",
        [
            "Google Cloud Console > APIs > YouTube Data API v3 > Anmeldedaten.",
            "Consola de Google Cloud > APIs > YouTube Data API v3 > Credenciales.",
            "Console Google Cloud > API > YouTube Data API v3 > Credenziali.",
        ],
    ),
    (
        "H:{} L:{}",
        ["H:{} T:{}", "Máx. {} Mín. {}", "Max {} Min {}"],
    ),
    (
        "Heavy Rain",
        ["Starkregen", "Lluvia intensa", "Pioggia intensa"],
    ),
    (
        "Hide all windows",
        [
            "Alle Fenster ausblenden",
            "Ocultar todas las ventanas",
            "Nascondi tutte le finestre",
        ],
    ),
    (
        "Hide every window, and bring them back.",
        [
            "Alle Fenster ausblenden und wieder zurückholen.",
            "Oculta todas las ventanas y vuelve a mostrarlas.",
            "Nascondi tutte le finestre e falle ricomparire.",
        ],
    ),
    ("High", ["Hoch", "Alto", "Alto"]),
    (
        "History is off",
        [
            "Verlauf deaktiviert",
            "Historial desactivado",
            "Cronologia disattivata",
        ],
    ),
    (
        "Host has no IPv4",
        [
            "Host hat keine IPv4",
            "El host no tiene IPv4",
            "L'host non ha IPv4",
        ],
    ),
    (
        "Host not found",
        [
            "Host nicht gefunden",
            "Host no encontrado",
            "Host non trovato",
        ],
    ),
    (
        "How fast the dock comes and goes, and how long it waits before leaving.",
        [
            "Wie schnell das Dock erscheint und verschwindet und wie lange es vorher wartet.",
            "La velocidad con la que el dock aparece y se oculta, y cuánto espera antes de irse.",
            "Quanto velocemente il dock appare e scompare, e quanto attende prima di andarsene.",
        ],
    ),
    (
        "How much of the month is behind you.",
        [
            "Wie viel vom Monat schon hinter dir liegt.",
            "Cuánto del mes ya ha pasado.",
            "Quanto del mese è già passato.",
        ],
    ),
    (
        "How much of today is behind you.",
        [
            "Wie viel vom heutigen Tag schon hinter dir liegt.",
            "Cuánto del día de hoy ya ha pasado.",
            "Quanto della giornata è già passato.",
        ],
    ),
    ("Humidity", ["Luftfeuchtigkeit", "Humedad", "Umidità"]),
    (
        "Icon spacing",
        ["Symbolabstand", "Espaciado de iconos", "Spaziatura icone"],
    ),
    (
        "In Steam's Privacy Settings, set Friends List to Public",
        [
            "Stelle in den Steam-Datenschutzeinstellungen die Freundesliste auf Öffentlich",
            "En la configuración de privacidad de Steam, pon Lista de amigos en Público",
            "Nelle impostazioni privacy di Steam, imposta Lista amici su Pubblico",
        ],
    ),
    (
        "In Steam's Privacy Settings, set Game details to Public",
        [
            "Stelle in den Steam-Datenschutzeinstellungen die Spieldetails auf Öffentlich",
            "En la configuración de privacidad de Steam, pon Detalles de juegos en Público",
            "Nelle impostazioni privacy di Steam, imposta Dettagli giochi su Pubblico",
        ],
    ),
    (
        "In place of Windows search. Not while an app run as administrator is in front.",
        [
            "Anstelle der Windows-Suche. Nicht, solange eine als Administrator ausgeführte App im Vordergrund ist.",
            "En lugar de la búsqueda de Windows. No mientras una app ejecutada como administrador esté delante.",
            "Al posto della ricerca di Windows. Non mentre un’app eseguita come amministratore è in primo piano.",
        ],
    ),
    (
        "Insight (optional)",
        [
            "Insight (optional)",
            "Insight (opcional)",
            "Insight (facoltativo)",
        ],
    ),
    ("Install", ["Installieren", "Instalar", "Installa"]),
    (
        "Install Glint",
        ["Glint installieren", "Instalar Glint", "Installa Glint"],
    ),
    (
        "Install Glint in",
        [
            "Glint installieren in",
            "Instalar Glint en",
            "Installa Glint in",
        ],
    ),
    (
        "Install an earlier version",
        [
            "Eine frühere Version installieren",
            "Instalar una versión anterior",
            "Installa una versione precedente",
        ],
    ),
    (
        "Install anyway",
        [
            "Trotzdem installieren",
            "Instalar de todos modos",
            "Installa comunque",
        ],
    ),
    (
        "Install folder",
        [
            "Installationsordner",
            "Carpeta de instalación",
            "Cartella di installazione",
        ],
    ),
    (
        "Installation",
        ["Installation", "Instalación", "Installazione"],
    ),
    (
        "Installing…",
        ["Installation …", "Instalando…", "Installazione…"],
    ),
    (
        "Its ID or link, used instead of the event",
        [
            "ID oder Link, hat Vorrang vor dem Ereignis",
            "Su ID o enlace, prevalece sobre el evento",
            "Il suo ID o link, ha la precedenza sull'evento",
        ],
    ),
    ("Jan", ["Jan", "ene", "gen"]),
    ("Jul", ["Jul", "jul", "lug"]),
    ("Jun", ["Jun", "jun", "giu"]),
    ("Keyboard", ["Tastatur", "Teclado", "Tastiera"]),
    ("Language", ["Sprache", "Idioma", "Lingua"]),
    ("Lap {}", ["Runde {}", "Vuelta {}", "Giro {}"]),
    ("Large", ["Groß", "Amplio", "Ampio"]),
    (
        "Latency, jitter and packet loss to your router, 1.1.1.1 or a game server, with a live chart.",
        [
            "Latenz, Jitter und Paketverlust zu deinem Router, 1.1.1.1 oder einem Spieleserver, mit Live-Diagramm.",
            "Latencia, jitter y pérdida de paquetes hacia tu router, 1.1.1.1 o un servidor de juegos, con un gráfico en directo.",
            "Latenza, jitter e perdita di pacchetti verso il router, 1.1.1.1 o un server di gioco, con un grafico in tempo reale.",
        ],
    ),
    (
        "Launch when Windows starts",
        [
            "Beim Start von Windows starten",
            "Iniciar con Windows",
            "Avvia con Windows",
        ],
    ),
    (
        "Layout, widgets, screen time",
        [
            "Layout, Widgets, Bildschirmzeit",
            "Diseño, widgets, tiempo de pantalla",
            "Layout, widget, tempo di utilizzo",
        ],
    ),
    (
        "LeetCode Stats",
        [
            "LeetCode-Statistik",
            "Estadísticas de LeetCode",
            "Statistiche LeetCode",
        ],
    ),
    (
        "LeetCode user name",
        [
            "LeetCode-Benutzername",
            "Nombre de usuario de LeetCode",
            "Nome utente LeetCode",
        ],
    ),
    ("Light", ["Hell", "Claro", "Chiaro"]),
    (
        "Lights, plugs and sensors from Home Assistant or Philips Hue, on your local network.",
        [
            "Lampen, Steckdosen und Sensoren von Home Assistant oder Philips Hue, im lokalen Netzwerk.",
            "Luces, enchufes y sensores de Home Assistant o Philips Hue, en tu red local.",
            "Luci, prese e sensori da Home Assistant o Philips Hue, sulla tua rete locale.",
        ],
    ),
    ("Living room", ["Wohnzimmer", "Salón", "Soggiorno"]),
    ("Loading…", ["Wird geladen…", "Cargando…", "Caricamento…"]),
    ("Lock", ["Sperren", "Bloquear", "Blocca"]),
    ("Long break", ["Lange Pause", "Pausa larga", "Pausa lunga"]),
    (
        "Long break (min)",
        [
            "Lange Pause (Min.)",
            "Descanso largo (min)",
            "Pausa lunga (min)",
        ],
    ),
    ("Lost", ["Verloren", "Perdido", "Perso"]),
    ("Low", ["Niedrig", "Bajo", "Basso"]),
    (
        "Low battery",
        ["Akku schwach", "Batería baja", "Batteria scarica"],
    ),
    ("Mar", ["Mär", "mar", "mar"]),
    ("Max combo", ["Max. Combo", "Combo máximo", "Combo massima"]),
    ("May", ["Mai", "mayo", "maggio"]),
    ("Measure", ["Kennzahl", "Métrica", "Metrica"]),
    (
        "Measuring…",
        ["Wird gemessen…", "Midiendo…", "Misurazione…"],
    ),
    (
        "Meeting notes\nDiscuss launch timeline and assign owners for each workstream.",
        [
            "Besprechungsnotizen\nZeitplan für den Launch besprechen und für jeden Bereich Verantwortliche festlegen.",
            "Notas de la reunión\nHablar del calendario de lanzamiento y asignar un responsable a cada línea de trabajo.",
            "Note della riunione\nDiscutere la tabella di marcia del lancio e assegnare un responsabile per ogni flusso di lavoro.",
        ],
    ),
    (
        "Meeting notes\nDiscuss launch timeline and assign owners.",
        [
            "Besprechungsnotizen\nZeitplan für den Launch besprechen und Verantwortliche festlegen.",
            "Notas de la reunión\nHablar del calendario de lanzamiento y asignar responsables.",
            "Note della riunione\nDiscutere il calendario del lancio e assegnare i responsabili.",
        ],
    ),
    ("Microphone", ["Mikrofon", "Micrófono", "Microfono"]),
    (
        "Minimized windows are drawn into their icon in the dock.",
        [
            "Minimierte Fenster werden in ihr Symbol im Dock gezogen.",
            "Las ventanas minimizadas entran en su icono del dock.",
            "Le finestre ridotte a icona rientrano nella loro icona nel dock.",
        ],
    ),
    ("Minutes", ["Minuten", "Minutos", "Minuti"]),
    ("Moderate", ["Mäßig", "Moderado", "Moderato"]),
    ("Mon", ["Mo", "lun", "lun"]),
    ("Month", ["Monat", "Mes", "Mese"]),
    (
        "Month Progress",
        [
            "Monatsfortschritt",
            "Progreso del mes",
            "Avanzamento del mese",
        ],
    ),
    ("Monthly", ["Monat", "Mensual", "Mensile"]),
    (
        "Mostly Clear",
        [
            "Überwiegend klar",
            "Mayormente despejado",
            "Prevalentemente sereno",
        ],
    ),
    (
        "Mostly Sunny",
        [
            "Überwiegend sonnig",
            "Mayormente soleado",
            "Prevalentemente soleggiato",
        ],
    ),
    ("Music", ["Musik", "Música", "Musica"]),
    ("Muted", ["Stumm", "Silenciado", "Disattivato"]),
    (
        "Needed for notifications and pull requests; stars are public.",
        [
            "Nötig für Benachrichtigungen und Pull-Requests; Sterne sind öffentlich.",
            "Necesario para las notificaciones y las pull requests; las estrellas son públicas.",
            "Serve per notifiche e pull request; le stelle sono pubbliche.",
        ],
    ),
    ("Network", ["Netzwerk", "Red", "Rete"]),
    (
        "New event",
        ["Neuer Termin", "Nuevo evento", "Nuovo evento"],
    ),
    ("New note", ["Neue Notiz", "Nueva nota", "Nuova nota"]),
    (
        "New users",
        ["Neue Nutzer", "Usuarios nuevos", "Nuovi utenti"],
    ),
    (
        "Next 24 hours",
        ["Nächste 24 Stunden", "Próximas 24 horas", "Prossime 24 ore"],
    ),
    (
        "Next Wallpaper",
        [
            "Nächster Hintergrund",
            "Siguiente fondo de pantalla",
            "Sfondo successivo",
        ],
    ),
    (
        "No Claude Code logs on this PC",
        [
            "Keine Claude-Code-Protokolle auf diesem PC",
            "No hay registros de Claude Code en este PC",
            "Nessun log di Claude Code su questo PC",
        ],
    ),
    (
        "No Codex activity yet",
        [
            "Noch keine Codex-Aktivität",
            "Todavía no hay actividad de Codex",
            "Nessuna attività di Codex per ora",
        ],
    ),
    (
        "No adapter",
        ["Kein Adapter", "Sin adaptador", "Nessun adattatore"],
    ),
    (
        "No additional text",
        [
            "Kein weiterer Text",
            "Sin texto adicional",
            "Nessun testo aggiuntivo",
        ],
    ),
    (
        "No battery",
        ["Kein Akku", "Sin batería", "Nessuna batteria"],
    ),
    (
        "No data for this period.",
        [
            "Keine Daten für diesen Zeitraum.",
            "Sin datos para este periodo.",
            "Nessun dato per questo periodo.",
        ],
    ),
    (
        "No devices paired",
        [
            "Keine Geräte gekoppelt",
            "No hay dispositivos emparejados",
            "Nessun dispositivo associato",
        ],
    ),
    (
        "No friends online",
        [
            "Keine Freunde online",
            "Ningún amigo en línea",
            "Nessun amico online",
        ],
    ),
    (
        "No limits reported yet.",
        [
            "Noch keine Limits gemeldet.",
            "Todavía no se ha informado de ningún límite.",
            "Nessun limite segnalato finora.",
        ],
    ),
    ("No one", ["Niemand", "Nadie", "Nessuno"]),
    (
        "No output",
        ["Keine Ausgabe", "Sin salida", "Nessuna uscita"],
    ),
    (
        "No plays in the last 24 hours",
        [
            "Keine Plays in den letzten 24 Stunden",
            "Sin partidas en las últimas 24 horas",
            "Nessuna partita nelle ultime 24 ore",
        ],
    ),
    (
        "No rank history yet.",
        [
            "Noch kein Rangverlauf.",
            "Todavía no hay historial de ranking.",
            "Nessuna cronologia della classifica per ora.",
        ],
    ),
    (
        "No ranked plays yet",
        [
            "Noch keine Ranked-Plays",
            "Todavía no hay partidas clasificatorias",
            "Nessuna partita classificata per ora",
        ],
    ),
    (
        "No recent games",
        [
            "Keine aktuellen Spiele",
            "Sin juegos recientes",
            "Nessun gioco recente",
        ],
    ),
    (
        "No result for “{}”",
        [
            "Kein Ergebnis für „{}“",
            "Sin resultados para «{}»",
            "Nessun risultato per «{}»",
        ],
    ),
    (
        "No router found",
        [
            "Kein Router gefunden",
            "No se encontró el router",
            "Nessun router trovato",
        ],
    ),
    ("No sensor", ["Kein Sensor", "Sin sensor", "Nessun sensore"]),
    (
        "No upcoming events",
        [
            "Keine anstehenden Termine",
            "No hay eventos próximos",
            "Nessun evento in arrivo",
        ],
    ),
    (
        "Nobody to play with right now",
        [
            "Gerade niemand zum Spielen da",
            "Nadie con quien jugar ahora mismo",
            "Nessuno con cui giocare al momento",
        ],
    ),
    (
        "Not connected yet",
        [
            "Noch nicht verbunden",
            "Aún no conectado",
            "Non ancora collegato",
        ],
    ),
    (
        "Note (the first line is its title)",
        [
            "Notiz (die erste Zeile ist der Titel)",
            "Nota (la primera línea es el título)",
            "Nota (la prima riga è il titolo)",
        ],
    ),
    ("Notes", ["Notizen", "Notas", "Note"]),
    (
        "Nothing connected",
        ["Nichts verbunden", "Nada conectado", "Niente connesso"],
    ),
    (
        "Nothing copied yet",
        [
            "Noch nichts kopiert",
            "Nada copiado todavía",
            "Nessun elemento copiato",
        ],
    ),
    (
        "Nothing on {}",
        ["Nichts am {}", "Nada el {}", "Niente il {}"],
    ),
    (
        "Nothing played in the last 2 weeks",
        [
            "In den letzten 2 Wochen nichts gespielt",
            "Nada jugado en las últimas 2 semanas",
            "Nessun gioco nelle ultime 2 settimane",
        ],
    ),
    (
        "Nothing to show",
        [
            "Nichts anzuzeigen",
            "Nada que mostrar",
            "Niente da mostrare",
        ],
    ),
    (
        "Nothing to show for now.",
        [
            "Gerade gibt es nichts anzuzeigen.",
            "De momento no hay nada que mostrar.",
            "Per ora non c'è nulla da mostrare.",
        ],
    ),
    (
        "Notification Center",
        [
            "Benachrichtigungscenter",
            "Centro de notificaciones",
            "Centro notifiche",
        ],
    ),
    (
        "Notification centre",
        [
            "Benachrichtigungscenter",
            "Centro de notificaciones",
            "Centro notifiche",
        ],
    ),
    (
        "Notifications",
        ["Benachrichtigungen", "Notificaciones", "Notifiche"],
    ),
    (
        "Notifications, open pull requests and stars.",
        [
            "Benachrichtigungen, offene Pull-Requests und Sterne.",
            "Notificaciones, pull requests abiertas y estrellas.",
            "Notifiche, pull request aperte e stelle.",
        ],
    ),
    ("Nov", ["Nov", "nov", "nov"]),
    ("Now", ["Jetzt", "Ahora", "Ora"]),
    (
        "Now Playing",
        ["Aktuelle Wiedergabe", "Reproduciendo", "In riproduzione"],
    ),
    (
        "Now Playing Bar",
        [
            "Wiedergabeleiste",
            "Barra de reproducción",
            "Barra di riproduzione",
        ],
    ),
    (
        "Now Playing Compact",
        [
            "Aktuelle Wiedergabe kompakt",
            "Reproduciendo compacto",
            "In riproduzione compatto",
        ],
    ),
    (
        "Now Playing Mini",
        [
            "Aktuelle Wiedergabe mini",
            "Reproduciendo mini",
            "In riproduzione mini",
        ],
    ),
    (
        "Number of events",
        [
            "Anzahl der Ereignisse",
            "Número de eventos",
            "Numero di eventi",
        ],
    ),
    (
        "OAuth client ID",
        ["OAuth-Client-ID", "ID de cliente OAuth", "ID client OAuth"],
    ),
    (
        "OAuth client secret",
        [
            "OAuth-Client-Secret",
            "Secreto de cliente OAuth",
            "Segreto client OAuth",
        ],
    ),
    ("Oct", ["Okt", "oct", "ott"]),
    ("Off", ["Aus", "Desactivado", "Disattivato"]),
    ("Offline", ["Offline", "Sin conexión", "Offline"]),
    (
        "Offline · retrying soon",
        [
            "Offline · neuer Versuch gleich",
            "Sin conexión · reintentando pronto",
            "Offline · nuovo tentativo a breve",
        ],
    ),
    ("On", ["Ein", "Activado", "Attivato"]),
    ("On battery", ["Akkubetrieb", "Con batería", "A batteria"]),
    (
        "On-screen Keyboard",
        [
            "Bildschirmtastatur",
            "Teclado en pantalla",
            "Tastiera su schermo",
        ],
    ),
    (
        "On-screen keyboard",
        [
            "Bildschirmtastatur",
            "Teclado en pantalla",
            "Tastiera su schermo",
        ],
    ),
    ("Online", ["Online", "En línea", "Online"]),
    (
        "Open the Notification Center from the dock.",
        [
            "Das Benachrichtigungscenter aus dem Dock öffnen.",
            "Abre el centro de notificaciones desde el dock.",
            "Apri il centro notifiche dal dock.",
        ],
    ),
    (
        "Operating systems",
        [
            "Betriebssysteme",
            "Sistemas operativos",
            "Sistemi operativi",
        ],
    ),
    ("Options", ["Optionen", "Opciones", "Opzioni"]),
    (
        "Pageviews",
        [
            "Seitenaufrufe",
            "Vistas de página",
            "Visualizzazioni di pagina",
        ],
    ),
    (
        "Pair (Binance)",
        ["Paar (Binance)", "Par (Binance)", "Coppia (Binance)"],
    ),
    (
        "Partly Cloudy",
        [
            "Teilweise bewölkt",
            "Parcialmente nublado",
            "Parzialmente nuvoloso",
        ],
    ),
    (
        "Paste the key",
        ["Schlüssel einfügen", "Pega la clave", "Incolla la chiave"],
    ),
    ("Pause", ["Pause", "Pausa", "Pausa"]),
    ("Peak", ["Spitze", "Pico", "Picco"]),
    ("Performance", ["Leistung", "Rendimiento", "Prestazioni"]),
    ("Period", ["Zeitraum", "Periodo", "Periodo"]),
    (
        "Personal API key",
        [
            "Persönlicher API-Schlüssel",
            "Clave de API personal",
            "Chiave API personale",
        ],
    ),
    (
        "Personal access token",
        [
            "Persönliches Zugriffstoken",
            "Token de acceso personal",
            "Token di accesso personale",
        ],
    ),
    (
        "Physical memory in use, from the system provider.",
        [
            "Belegter physischer Speicher, vom Systemanbieter.",
            "Memoria física en uso, del proveedor del sistema.",
            "Memoria fisica in uso, dal fornitore di sistema.",
        ],
    ),
    ("Picture", ["Bild", "Imagen", "Immagine"]),
    ("Pigeon", ["Taube", "Paloma", "Piccione"]),
    ("Plan", ["Tarif", "Plan", "Piano"]),
    (
        "Play count",
        ["Anzahl Plays", "Partidas jugadas", "Numero di partite"],
    ),
    (
        "Play something to see it here",
        [
            "Spiel etwas ab, um es hier zu sehen",
            "Reproduce algo para verlo aquí",
            "Riproduci qualcosa per vederlo qui",
        ],
    ),
    (
        "Play time",
        ["Spielzeit", "Tiempo de juego", "Tempo di gioco"],
    ),
    ("Plugged in", ["Angeschlossen", "Conectada", "Collegato"]),
    (
        "PostHog > Settings > Personal API keys, with the Query (read) scope. The project ID is under Project settings.",
        [
            "PostHog > Settings > Personal API keys, mit dem Scope Query (Lesen). Die Projekt-ID steht unter Project settings.",
            "PostHog > Settings > Personal API keys, con el ámbito Query (lectura). El ID del proyecto está en Project settings.",
            "PostHog > Settings > Personal API keys, con l'ambito Query (lettura). L'ID del progetto si trova in Project settings.",
        ],
    ),
    (
        "PostHog Chart",
        ["PostHog-Diagramm", "Gráfico de PostHog", "Grafico PostHog"],
    ),
    (
        "Problems solved and your streak.",
        [
            "Gelöste Aufgaben und deine Serie.",
            "Problemas resueltos y tu racha.",
            "Problemi risolti e la tua serie.",
        ],
    ),
    (
        "Processor load",
        [
            "Prozessorlast",
            "Carga del procesador",
            "Carico del processore",
        ],
    ),
    (
        "Processor load from the system provider.",
        [
            "Prozessorauslastung vom Systemanbieter.",
            "Carga del procesador, del proveedor del sistema.",
            "Carico del processore, dal fornitore di sistema.",
        ],
    ),
    (
        "Profile is private",
        [
            "Profil ist privat",
            "El perfil es privado",
            "Il profilo è privato",
        ],
    ),
    (
        "Project ID",
        ["Projekt-ID", "ID del proyecto", "ID progetto"],
    ),
    (
        "Quick Toggles",
        ["Schnellschalter", "Accesos rápidos", "Interruttori rapidi"],
    ),
    (
        "Quick switches",
        [
            "Schnellschalter",
            "Interruptores rápidos",
            "Interruttori rapidi",
        ],
    ),
    (
        "Quick view",
        ["Schnellansicht", "Vista rápida", "Vista rapida"],
    ),
    ("RAM", ["Arbeitsspeicher", "Memoria RAM", "Memoria RAM"]),
    ("Rain", ["Regen", "Lluvia", "Pioggia"]),
    ("Rank {}", ["Rang {}", "Ranking {}", "Posizione {}"]),
    (
        "Ranked score",
        [
            "Ranked-Punktzahl",
            "Puntuación clasificatoria",
            "Punteggio classificato",
        ],
    ),
    ("Rat", ["Ratte", "Rata", "Ratto"]),
    ("Reading…", ["Lese…", "Leyendo…", "Lettura…"]),
    ("Recent", ["Zuletzt", "Reciente", "Recenti"]),
    (
        "Recent plays",
        ["Letzte Plays", "Jugadas recientes", "Giocate recenti"],
    ),
    (
        "Recycle Bin",
        ["Papierkorb", "Papelera de reciclaje", "Cestino"],
    ),
    ("Region", ["Region", "Región", "Regione"]),
    (
        "Reinstall",
        ["Neu installieren", "Reinstalar", "Reinstalla"],
    ),
    (
        "Reinstall Glint",
        [
            "Glint neu installieren",
            "Reinstalar Glint",
            "Reinstalla Glint",
        ],
    ),
    ("Remove", ["Entfernen", "Quitar", "Rimuovi"]),
    (
        "Remove from quick view",
        [
            "Aus der Schnellansicht entfernen",
            "Quitar de la vista rápida",
            "Rimuovi dalla vista rapida",
        ],
    ),
    (
        "Remove from the drop",
        [
            "Aus dem Tropfen entfernen",
            "Quitar de la gota",
            "Rimuovi dalla goccia",
        ],
    ),
    (
        "Removing files",
        [
            "Dateien werden entfernt",
            "Eliminando archivos",
            "Rimozione dei file",
        ],
    ),
    ("Renew…", ["Erneuern…", "Renovar…", "Rinnova…"]),
    (
        "Reply to the design review",
        [
            "Auf das Design-Review antworten",
            "Responder a la revisión de diseño",
            "Rispondere alla revisione del design",
        ],
    ),
    ("Resets", ["Zurückgesetzt", "Se restablece", "Si azzera"]),
    ("Restore", ["Wiederherstellen", "Restaurar", "Ripristina"]),
    ("Resume", ["Fortsetzen", "Reanudar", "Riprendi"]),
    (
        "Right-click the bar to open Settings, or press the Windows key and Glint's.",
        [
            "Rechtsklick auf die Leiste öffnet die Einstellungen, oder drücke die Windows-Taste und die von Glint.",
            "Haz clic derecho en la barra para abrir los Ajustes, o pulsa la tecla Windows y la de Glint.",
            "Fai clic destro sulla barra per aprire le Impostazioni, oppure premi il tasto Windows e quello di Glint.",
        ],
    ),
    (
        "Round cover with a progress ring; click to play or pause.",
        [
            "Rundes Cover mit Fortschrittsring; klicken zum Abspielen oder Pausieren.",
            "Portada redonda con un anillo de progreso; haz clic para reproducir o pausar.",
            "Copertina rotonda con un anello di avanzamento; fai clic per riprodurre o mettere in pausa.",
        ],
    ),
    ("Rounds", ["Runden", "Rondas", "Sessioni"]),
    (
        "Router (local network)",
        [
            "Router (lokales Netz)",
            "Router (red local)",
            "Router (rete locale)",
        ],
    ),
    ("Sat", ["Sa", "sáb", "sab"]),
    ("Save", ["Speichern", "Guardar", "Salva"]),
    (
        "Screenshot",
        ["Bildschirmfoto", "Captura de pantalla", "Screenshot"],
    ),
    (
        "Screenshot Capture",
        ["Bildschirmfoto", "Captura de pantalla", "Screenshot"],
    ),
    ("Seagull", ["Möwe", "Gaviota", "Gabbiano"]),
    ("Search", ["Suche", "Búsqueda", "Ricerca"]),
    (
        "Search or open",
        ["Suchen oder öffnen", "Buscar o abrir", "Cerca o apri"],
    ),
    (
        "Search the web, or type a folder path to open it.",
        [
            "Im Web suchen oder einen Ordnerpfad eingeben, um ihn zu öffnen.",
            "Busca en la web o escribe la ruta de una carpeta para abrirla.",
            "Cerca sul web, o digita il percorso di una cartella per aprirla.",
        ],
    ),
    ("Search with", ["Suchen mit", "Buscar con", "Cerca con"]),
    ("Sep", ["Sep", "sep", "set"]),
    ("Session", ["Sitzung", "Sesión", "Sessione"]),
    (
        "Set a host in settings",
        [
            "Lege in den Einstellungen einen Host fest",
            "Indica un host en los ajustes",
            "Imposta un host nelle impostazioni",
        ],
    ),
    (
        "Set city",
        ["Stadt wählen", "Elegir ciudad", "Imposta città"],
    ),
    (
        "Setting up Windows",
        [
            "Windows wird eingerichtet",
            "Configurando Windows",
            "Configurazione di Windows",
        ],
    ),
    (
        "Settings",
        ["Einstellungen", "Configuración", "Impostazioni"],
    ),
    ("Sheep", ["Schaf", "Oveja", "Pecora"]),
    (
        "Ship the 0.1.11 update",
        [
            "Update 0.1.11 veröffentlichen",
            "Publicar la actualización 0.1.11",
            "Pubblicare l'aggiornamento 0.1.11",
        ],
    ),
    (
        "Short break (min)",
        [
            "Kurze Pause (Min.)",
            "Descanso corto (min)",
            "Pausa breve (min)",
        ],
    ),
    (
        "Show Desktop",
        ["Desktop anzeigen", "Mostrar escritorio", "Mostra desktop"],
    ),
    (
        "Show Now Playing when music starts",
        [
            "„Aktuelle Wiedergabe“ zeigen, wenn Musik startet",
            "Mostrar «Reproduciendo» cuando empiece la música",
            "Mostra «In riproduzione» quando parte la musica",
        ],
    ),
    (
        "Show an insight…",
        [
            "Eine Analyse anzeigen …",
            "Mostrar un análisis…",
            "Mostra un'analisi…",
        ],
    ),
    (
        "Show desktop",
        ["Desktop anzeigen", "Mostrar escritorio", "Mostra desktop"],
    ),
    (
        "Silence Windows notifications in one click.",
        [
            "Windows-Benachrichtigungen mit einem Klick stummschalten.",
            "Silencia las notificaciones de Windows con un clic.",
            "Silenzia le notifiche di Windows con un clic.",
        ],
    ),
    ("Site", ["Website", "Sitio", "Sito"]),
    ("Size", ["Größe", "Tamaño", "Dimensione"]),
    ("Slow", ["Langsam", "Lento", "Lento"]),
    (
        "Smart Home",
        ["Smart Home", "Casa inteligente", "Casa intelligente"],
    ),
    ("Snake", ["Schlange", "Serpiente", "Serpente"]),
    ("Snooze", ["Schlummermodus", "En pausa", "Sospeso"]),
    ("Snow", ["Schnee", "Nieve", "Neve"]),
    (
        "Something went wrong.",
        [
            "Etwas ist schiefgelaufen.",
            "Algo ha salido mal.",
            "Qualcosa è andato storto.",
        ],
    ),
    ("Speakers", ["Lautsprecher", "Altavoces", "Altoparlanti"]),
    ("Stars", ["Sterne", "Estrellas", "Stelle"]),
    (
        "Start Glint when done",
        [
            "Glint nach Abschluss starten",
            "Iniciar Glint al terminar",
            "Avvia Glint al termine",
        ],
    ),
    (
        "Start menu shortcut",
        [
            "Startmenü-Verknüpfung",
            "Acceso directo en el menú Inicio",
            "Collegamento nel menu Start",
        ],
    ),
    (
        "Start, pause and lap from the bar; the card keeps every lap.",
        [
            "Starten, pausieren und Runden nehmen in der Leiste; die Karte behält jede Runde.",
            "Inicia, pausa y marca vueltas desde la barra; la tarjeta guarda cada vuelta.",
            "Avvia, metti in pausa e segna i giri dalla barra; la scheda tiene ogni giro.",
        ],
    ),
    (
        "Stats API key",
        [
            "Stats-API-Schlüssel",
            "Clave de la API de Stats",
            "Chiave API Stats",
        ],
    ),
    (
        "Steam > Edit Profile > Privacy Settings: set My profile and Game details to Public",
        [
            "Steam > Profil bearbeiten > Datenschutzeinstellungen: Mein Profil und Spieldetails auf Öffentlich setzen",
            "Steam > Editar perfil > Configuración de privacidad: pon Mi perfil y Detalles de juegos en Público",
            "Steam > Modifica profilo > Impostazioni privacy: imposta Il mio profilo e Dettagli giochi su Pubblico",
        ],
    ),
    (
        "Steam Web API key",
        [
            "Steam-Web-API-Schlüssel",
            "Clave de API web de Steam",
            "Chiave API Web di Steam",
        ],
    ),
    ("Stop", ["Stopp", "Detener", "Ferma"]),
    ("Stopwatch", ["Stoppuhr", "Cronómetro", "Cronometro"]),
    (
        "Storage",
        ["Speicherplatz", "Almacenamiento", "Spazio di archiviazione"],
    ),
    (
        "Subscribers on your YouTube channel, via your own API key.",
        [
            "Abonnenten deines YouTube-Kanals, über deinen eigenen API-Schlüssel.",
            "Suscriptores de tu canal de YouTube, con tu propia clave de API.",
            "Gli iscritti al tuo canale YouTube, con la tua chiave API.",
        ],
    ),
    ("Sun", ["So", "dom", "dom"]),
    (
        "Sun times and where the sun is in its arc.",
        [
            "Sonnenzeiten und wo die Sonne auf ihrer Bahn steht.",
            "Las horas del sol y dónde está en su recorrido.",
            "Gli orari del sole e dove si trova lungo il suo arco.",
        ],
    ),
    ("Sunny", ["Sonnig", "Soleado", "Soleggiato"]),
    ("Sunrise", ["Sonnenaufgang", "Salida del sol", "Alba"]),
    (
        "Sunrise & Sunset",
        [
            "Sonnenauf- und -untergang",
            "Amanecer y atardecer",
            "Alba e tramonto",
        ],
    ),
    ("Sunset", ["Sonnenuntergang", "Puesta del sol", "Tramonto"]),
    (
        "Switch Windows between light and dark mode.",
        [
            "Windows zwischen hellem und dunklem Modus umschalten.",
            "Cambia Windows entre el modo claro y el oscuro.",
            "Passa Windows dalla modalità chiara a quella scura.",
        ],
    ),
    ("System", ["System", "Sistema", "Sistema"]),
    (
        "Task Manager",
        [
            "Task-Manager",
            "Administrador de tareas",
            "Gestione attività",
        ],
    ),
    ("Temperature", ["Temperatur", "Temperatura", "Temperatura"]),
    (
        "Thank you for trying it.",
        [
            "Danke fürs Ausprobieren.",
            "Gracias por probarlo.",
            "Grazie per averlo provato.",
        ],
    ),
    (
        "That isn't a SteamID64 (17 digits starting 7656119)",
        [
            "Das ist keine SteamID64 (17 Ziffern, beginnend mit 7656119)",
            "Eso no es un SteamID64 (17 dígitos que empiezan por 7656119)",
            "Non è un SteamID64 (17 cifre che iniziano con 7656119)",
        ],
    ),
    (
        "The charge as a ring round the number; a spark runs round it while plugged in.",
        [
            "Die Ladung als Ring um die Zahl; ein Funke läuft herum, solange das Gerät angeschlossen ist.",
            "La carga como un anillo alrededor del número; una chispa lo recorre mientras está enchufado.",
            "La carica come anello attorno al numero; una scintilla lo percorre mentre è collegato.",
        ],
    ),
    (
        "The current keyboard layout; click to switch.",
        [
            "Das aktuelle Tastaturlayout; klicken zum Wechseln.",
            "La distribución de teclado actual; haz clic para cambiarla.",
            "Il layout di tastiera attuale; fai clic per cambiarlo.",
        ],
    ),
    (
        "The install did not finish",
        [
            "Die Installation wurde nicht abgeschlossen",
            "La instalación no se completó",
            "L'installazione non è stata completata",
        ],
    ),
    (
        "The next hours: temperature, sky and rain chance.",
        [
            "Die nächsten Stunden: Temperatur, Himmel und Regenwahrscheinlichkeit.",
            "Las próximas horas: temperatura, cielo y probabilidad de lluvia.",
            "Le prossime ore: temperatura, cielo e probabilità di pioggia.",
        ],
    ),
    (
        "The on-screen keyboard, one click away.",
        [
            "Die Bildschirmtastatur, einen Klick entfernt.",
            "El teclado en pantalla, a un clic.",
            "La tastiera su schermo, a un clic.",
        ],
    ),
    (
        "The path must not have \".\" or \"..\" in it.",
        [
            "Der Pfad darf kein „.“ und kein „..“ enthalten.",
            "La ruta no debe contener «.» ni «..».",
            "Il percorso non deve contenere «.» né «..».",
        ],
    ),
    (
        "The system tray: icons of apps running in the background, in a grid above the dock.",
        [
            "Der Infobereich: Symbole von Apps im Hintergrund, als Raster über dem Dock.",
            "La bandeja del sistema: iconos de las apps en segundo plano, en cuadrícula sobre el dock.",
            "L'area di notifica: le icone delle app in background, in una griglia sopra il dock.",
        ],
    ),
    (
        "The three apps holding the most memory, added up as Task Manager does.",
        [
            "Die drei Apps mit dem meisten Speicher, zusammengezählt wie im Task-Manager.",
            "Las tres apps que más memoria ocupan, sumadas como lo hace el Administrador de tareas.",
            "Le tre app che occupano più memoria, sommate come fa Gestione attività.",
        ],
    ),
    (
        "The three apps using the most CPU right now; a click opens Task Manager.",
        [
            "Die drei Apps mit der höchsten CPU-Last gerade; ein Klick öffnet den Task-Manager.",
            "Las tres apps que más CPU usan ahora; un clic abre el Administrador de tareas.",
            "Le tre app che usano più CPU in questo momento; un clic apre Gestione attività.",
        ],
    ),
    (
        "The uninstall did not finish",
        [
            "Die Deinstallation wurde nicht abgeschlossen",
            "La desinstalación no se completó",
            "La disinstallazione non è stata completata",
        ],
    ),
    (
        "The year as a grid of dots, filling up.",
        [
            "Das Jahr als Punkteraster, das sich füllt.",
            "El año como una cuadrícula de puntos que se va llenando.",
            "L'anno come una griglia di punti che si riempie.",
        ],
    ),
    (
        "Theme Toggle",
        ["Design-Umschalter", "Cambio de tema", "Cambio tema"],
    ),
    (
        "This is the usage endpoint Claude Code itself calls. Anthropic doesn't document it publicly: it may stop working, and Anthropic's terms apply to your account.",
        [
            "Das ist der Nutzungs-Endpunkt, den Claude Code selbst aufruft. Anthropic dokumentiert ihn nicht öffentlich: Er kann aufhören zu funktionieren, und für dein Konto gelten die Bedingungen von Anthropic.",
            "Es el punto de acceso de uso que llama el propio Claude Code. Anthropic no lo documenta públicamente: puede dejar de funcionar, y se aplican las condiciones de Anthropic a tu cuenta.",
            "Questo è l'endpoint di utilizzo che Claude Code stesso chiama. Anthropic non lo documenta pubblicamente: potrebbe smettere di funzionare, e si applicano i termini di Anthropic al tuo account.",
        ],
    ),
    (
        "This path has characters Windows does not allow.",
        [
            "Dieser Pfad enthält Zeichen, die Windows nicht zulässt.",
            "Esta ruta contiene caracteres que Windows no admite.",
            "Questo percorso contiene caratteri che Windows non accetta.",
        ],
    ),
    ("Thu", ["Do", "jue", "gio"]),
    ("Thunderstorms", ["Gewitter", "Tormentas", "Temporali"]),
    ("Time", ["Uhrzeit", "Hora", "Ora"]),
    (
        "Time format",
        ["Zeitformat", "Formato de hora", "Formato dell'ora"],
    ),
    (
        "Time on red, date on black, current temperature.",
        [
            "Uhrzeit auf Rot, Datum auf Schwarz, aktuelle Temperatur.",
            "La hora sobre rojo, la fecha sobre negro, la temperatura actual.",
            "L'ora sul rosso, la data sul nero, la temperatura attuale.",
        ],
    ),
    ("Time's up", ["Zeit um", "Tiempo agotado", "Tempo scaduto"]),
    ("Timer", ["Timer", "Temporizador", "Timer"]),
    (
        "To-dos, one per line",
        [
            "Aufgaben, eine pro Zeile",
            "Tareas, una por línea",
            "Attività, una per riga",
        ],
    ),
    ("Today", ["Heute", "Hoy", "Oggi"]),
    (
        "Today on the left, the next days on the right.",
        [
            "Heute links, die nächsten Tage rechts.",
            "Hoy a la izquierda, los próximos días a la derecha.",
            "Oggi a sinistra, i prossimi giorni a destra.",
        ],
    ),
    (
        "Today's time in front of the PC, hour by hour, and every app's, by day and by week.",
        [
            "Deine heutige Zeit am PC, Stunde für Stunde, und die jeder App, pro Tag und pro Woche.",
            "Tu tiempo frente al PC hoy, hora a hora, y el de cada app, por día y por semana.",
            "Il tuo tempo davanti al PC oggi, ora per ora, e quello di ogni app, per giorno e per settimana.",
        ],
    ),
    ("Todos", ["Aufgaben", "Tareas", "Promemoria"]),
    ("Top CPU", ["Top-CPU", "Top CPU", "Top CPU"]),
    ("Top RAM", ["Top-Arbeitsspeicher", "Top RAM", "Top RAM"]),
    (
        "Top bar",
        ["Obere Leiste", "Barra superior", "Barra superiore"],
    ),
    (
        "Top bar drop",
        [
            "Tropfen der oberen Leiste",
            "Gota de la barra superior",
            "Goccia della barra in alto",
        ],
    ),
    (
        "Top play #{}",
        [
            "Bestes Play #{}",
            "Mejor jugada n.º {}",
            "Miglior giocata n. {}",
        ],
    ),
    ("Total", ["Gesamt", "Total", "Totale"]),
    ("Tray", ["Infobereich", "Bandeja", "Area di notifica"]),
    ("Try again", ["Erneut versuchen", "Reintentar", "Riprova"]),
    ("Tue", ["Di", "mar", "mar"]),
    (
        "Turned off",
        ["Ausgeschaltet", "Desactivado", "Disattivato"],
    ),
    (
        "Type a word to launch an app or an action.",
        [
            "Gib ein Wort ein, um eine App oder Aktion zu starten.",
            "Escribe una palabra para abrir una app o lanzar una acción.",
            "Digita una parola per avviare un'app o un'azione.",
        ],
    ),
    ("US Cloud", ["US-Cloud", "Nube de EE. UU.", "Cloud US"]),
    ("UV index", ["UV-Index", "Índice UV", "Indice UV"]),
    (
        "Unavailable",
        ["Nicht verfügbar", "No disponible", "Non disponibile"],
    ),
    (
        "Under a minute",
        [
            "Unter einer Minute",
            "Menos de un minuto",
            "Meno di un minuto",
        ],
    ),
    (
        "Uninstall",
        ["Deinstallieren", "Desinstalar", "Disinstalla"],
    ),
    (
        "Uninstall Glint",
        [
            "Glint deinstallieren",
            "Desinstalar Glint",
            "Disinstalla Glint",
        ],
    ),
    (
        "Uninstalling",
        ["Deinstallation", "Desinstalación", "Disinstallazione"],
    ),
    (
        "Uninstalling…",
        ["Deinstallation …", "Desinstalando…", "Disinstallazione…"],
    ),
    (
        "Unique users",
        ["Eindeutige Nutzer", "Usuarios únicos", "Utenti unici"],
    ),
    (
        "Unique visitors this week from PostHog, with the trend.",
        [
            "Eindeutige Besucher dieser Woche laut PostHog, mit Trend.",
            "Visitantes únicos de esta semana según PostHog, con la tendencia.",
            "I visitatori unici di questa settimana secondo PostHog, con l'andamento.",
        ],
    ),
    ("Unknown", ["Unbekannt", "Desconocido", "Sconosciuto"]),
    ("Unread", ["Ungelesen", "Sin leer", "Non letti"]),
    (
        "Unread GitHub notifications.",
        [
            "Ungelesene GitHub-Benachrichtigungen.",
            "Notificaciones de GitHub sin leer.",
            "Notifiche GitHub non lette.",
        ],
    ),
    (
        "Unread mail in your inbox.",
        [
            "Ungelesene Mails in deinem Posteingang.",
            "Correos sin leer en tu bandeja de entrada.",
            "La posta non letta nella tua casella.",
        ],
    ),
    (
        "Unread · +4 today",
        [
            "Ungelesen · +4 heute",
            "No leídos · +4 hoy",
            "Non letti · +4 oggi",
        ],
    ),
    ("Update", ["Aktualisieren", "Actualizar", "Aggiorna"]),
    (
        "Update Glint",
        ["Glint aktualisieren", "Actualizar Glint", "Aggiorna Glint"],
    ),
    (
        "Updated",
        ["Aktualisiert vor", "Actualizado hace", "Aggiornato da"],
    ),
    ("Updates", ["Updates", "Actualizaciones", "Aggiornamenti"]),
    (
        "User name",
        ["Benutzername", "Nombre de usuario", "Nome utente"],
    ),
    (
        "Users in total",
        ["Nutzer insgesamt", "Usuarios en total", "Utenti in totale"],
    ),
    (
        "Users in total (cumulative)",
        [
            "Nutzer insgesamt (kumuliert)",
            "Usuarios en total (acumulado)",
            "Utenti in totale (cumulativo)",
        ],
    ),
    (
        "Using the most CPU",
        ["Höchste CPU-Last", "Usando más CPU", "Che usano più CPU"],
    ),
    (
        "Using the most memory",
        [
            "Höchster Speicherverbrauch",
            "Usando más memoria",
            "Che usano più memoria",
        ],
    ),
    (
        "Version {} is already installed. Its files will be replaced; your settings are kept.",
        [
            "Version {} ist bereits installiert. Ihre Dateien werden ersetzt; deine Einstellungen bleiben erhalten.",
            "La versión {} ya está instalada. Sus archivos se reemplazarán; tus ajustes se conservan.",
            "La versione {} è già installata. I suoi file verranno sostituiti; le tue impostazioni restano.",
        ],
    ),
    (
        "Version {} is installed and will be replaced by {}. Your settings are kept.",
        [
            "Version {} ist installiert und wird durch {} ersetzt. Deine Einstellungen bleiben erhalten.",
            "La versión {} está instalada y se reemplazará por la {}. Tus ajustes se conservan.",
            "La versione {} è installata e verrà sostituita dalla {}. Le tue impostazioni restano.",
        ],
    ),
    (
        "Version {} is installed, but this installer carries the earlier {}. Your settings are kept, though an earlier version may not read what a newer one wrote.",
        [
            "Version {} ist installiert, dieses Installationsprogramm enthält aber die ältere {}. Deine Einstellungen bleiben erhalten, eine ältere Version liest aber womöglich nicht, was eine neuere geschrieben hat.",
            "La versión {} está instalada, pero este instalador contiene la anterior {}. Tus ajustes se conservan, aunque una versión anterior puede no leer lo que escribió una más reciente.",
            "La versione {} è installata, ma questo programma di installazione contiene la precedente {}. Le tue impostazioni restano, anche se una versione precedente potrebbe non leggere ciò che ne ha scritto una più recente.",
        ],
    ),
    ("Very high", ["Sehr hoch", "Muy alto", "Molto alto"]),
    (
        "Visitors this week from Plausible, with the trend.",
        [
            "Besucher dieser Woche laut Plausible, mit Trend.",
            "Visitantes de esta semana según Plausible, con la tendencia.",
            "I visitatori di questa settimana secondo Plausible, con l'andamento.",
        ],
    ),
    (
        "Volume for your current speakers or headphones. Click it for the volume of each app.",
        [
            "Lautstärke deiner aktuellen Lautsprecher oder Kopfhörer. Klicke für die Lautstärke jeder App.",
            "El volumen de tus altavoces o auriculares actuales. Haz clic para el volumen de cada app.",
            "Il volume degli altoparlanti o delle cuffie attuali. Fai clic per il volume di ogni app.",
        ],
    ),
    (
        "Wallpaper Gallery",
        [
            "Hintergrundgalerie",
            "Galería de fondos de pantalla",
            "Galleria sfondi",
        ],
    ),
    (
        "Wallpaper of the day",
        [
            "Hintergrund des Tages",
            "Fondo del día",
            "Sfondo del giorno",
        ],
    ),
    ("Weather", ["Wetter", "Tiempo", "Meteo"]),
    (
        "Weather Details",
        ["Wetterdetails", "Detalles del tiempo", "Dettagli meteo"],
    ),
    (
        "Weather Hourly",
        ["Stündliches Wetter", "Tiempo por horas", "Meteo orario"],
    ),
    (
        "Weather Status",
        ["Wetterstatus", "Estado del tiempo", "Stato meteo"],
    ),
    (
        "Weather Today & Forecast",
        [
            "Wetter heute und Vorhersage",
            "Tiempo de hoy y previsión",
            "Meteo di oggi e previsioni",
        ],
    ),
    ("Wed", ["Mi", "mié", "mer"]),
    ("Week", ["Woche", "Semana", "Settimana"]),
    (
        "Week of {}",
        ["Woche vom {}", "Semana del {}", "Settimana del {}"],
    ),
    (
        "Weekday, date, time and weather in a single tile.",
        [
            "Wochentag, Datum, Uhrzeit und Wetter in einer Kachel.",
            "Día de la semana, fecha, hora y tiempo en un solo mosaico.",
            "Giorno della settimana, data, ora e meteo in un solo riquadro.",
        ],
    ),
    ("Weekly", ["Wöchentlich", "Semanal", "Settimanale"]),
    ("Welcome", ["Willkommen", "Bienvenido", "Benvenuto"]),
    (
        "What the bin holds, and a click to empty it.",
        [
            "Was im Papierkorb liegt, und ein Klick zum Leeren.",
            "Lo que hay en la papelera, y un clic para vaciarla.",
            "Cosa contiene il cestino, e un clic per svuotarlo.",
        ],
    ),
    (
        "What you copied lately, from the Windows clipboard history. Click it to copy an item again, pin or delete it.",
        [
            "Was du zuletzt kopiert hast, aus dem Zwischenablageverlauf von Windows. Klicke darauf, um es erneut zu kopieren, anzuheften oder zu löschen.",
            "Lo que copiaste recientemente, del historial del Portapapeles de Windows. Haz clic para volver a copiarlo, fijarlo o eliminarlo.",
            "Ciò che hai copiato di recente, dalla cronologia Appunti di Windows. Fai clic per copiarlo di nuovo, fissarlo o eliminarlo.",
        ],
    ),
    (
        "What your Claude Code use would cost at API prices: today, this week, this month and since the start.",
        [
            "Was deine Claude-Code-Nutzung zu API-Preisen kosten würde: heute, diese Woche, diesen Monat und seit Beginn.",
            "Lo que costaría tu uso de Claude Code a precios de la API: hoy, esta semana, este mes y desde el principio.",
            "Quanto costerebbe il tuo uso di Claude Code ai prezzi dell'API: oggi, questa settimana, questo mese e dall'inizio.",
        ],
    ),
    (
        "Wi-Fi, Bluetooth, mobile hotspot and airplane mode.",
        [
            "WLAN, Bluetooth, mobiler Hotspot und Flugzeugmodus.",
            "Wi-Fi, Bluetooth, zona con cobertura inalámbrica móvil y modo avión.",
            "Wi-Fi, Bluetooth, hotspot mobile e modalità aereo.",
        ],
    ),
    (
        "Widget Stack",
        ["Widget-Stapel", "Pila de widgets", "Pila di widget"],
    ),
    ("Widgets", ["Widgets", "Widgets", "Widget"]),
    (
        "Widgets in the stack",
        [
            "Widgets im Stapel",
            "Widgets de la pila",
            "Widget nella pila",
        ],
    ),
    (
        "Win+S opens the launcher",
        [
            "Win+S öffnet den Starter",
            "Win+S abre el lanzador",
            "Win+S apre il launcher",
        ],
    ),
    ("Wind", ["Wind", "Viento", "Vento"]),
    (
        "Windows and top bar",
        [
            "Fenster und obere Leiste",
            "Ventanas y barra superior",
            "Finestre e barra superiore",
        ],
    ),
    (
        "Windows theme",
        ["Windows-Design", "Tema de Windows", "Tema di Windows"],
    ),
    ("Wolf", ["Wolf", "Lobo", "Lupo"]),
    ("X Profile", ["X-Profil", "Perfil de X", "Profilo X"]),
    (
        "Year Progress",
        [
            "Jahresfortschritt",
            "Progreso del año",
            "Avanzamento dell'anno",
        ],
    ),
    (
        "YouTube Data API key",
        [
            "YouTube-Data-API-Schlüssel",
            "Clave de YouTube Data API",
            "Chiave YouTube Data API",
        ],
    ),
    (
        "Your best osu! plays by pp.",
        [
            "Deine besten osu!-Plays nach pp.",
            "Tus mejores jugadas de osu! por pp.",
            "Le tue migliori giocate di osu! per pp.",
        ],
    ),
    (
        "Your contribution grid and streak.",
        [
            "Dein Beitragsraster und deine Serie.",
            "Tu cuadrícula de contribuciones y tu racha.",
            "La tua griglia dei contributi e la tua serie.",
        ],
    ),
    (
        "Your latest note, one click from editing.",
        [
            "Deine letzte Notiz, einen Klick vom Bearbeiten entfernt.",
            "Tu última nota, a un clic de editarla.",
            "La tua ultima nota, a un clic dalla modifica.",
        ],
    ),
    (
        "Your latest osu! plays: grade, map, pp and accuracy.",
        [
            "Deine neuesten osu!-Plays: Note, Map, pp und Genauigkeit.",
            "Tus últimas jugadas de osu!: nota, mapa, pp y precisión.",
            "Le tue ultime giocate di osu!: voto, mappa, pp e precisione.",
        ],
    ),
    (
        "Your next event and how soon it starts. Paste the iCal links of your Google, Outlook or iCloud calendars.",
        [
            "Dein nächster Termin und wie bald er beginnt. Füge die iCal-Links deiner Google-, Outlook- oder iCloud-Kalender ein.",
            "Tu próximo evento y cuánto falta para que empiece. Pega los enlaces iCal de tus calendarios de Google, Outlook o iCloud.",
            "Il tuo prossimo evento e tra quanto inizia. Incolla i link iCal dei tuoi calendari Google, Outlook o iCloud.",
        ],
    ),
    (
        "Your next open task with a progress ring; tick it off from the dock.",
        [
            "Deine nächste offene Aufgabe mit Fortschrittsring; hak sie im Dock ab.",
            "Tu próxima tarea pendiente con un anillo de progreso; márcala desde el dock.",
            "La tua prossima attività aperta con un anello di avanzamento; spuntala dal dock.",
        ],
    ),
    (
        "Your osu! avatar, global rank, pp, accuracy and level.",
        [
            "Dein osu!-Avatar, globaler Rang, pp, Genauigkeit und Level.",
            "Tu avatar de osu!, rango global, pp, precisión y nivel.",
            "Il tuo avatar osu!, rango globale, pp, precisione e livello.",
        ],
    ),
    (
        "Your osu! global rank and how it moved over the last 30 days.",
        [
            "Dein globaler osu!-Rang und wie er sich in den letzten 30 Tagen bewegt hat.",
            "Tu rango global en osu! y cómo ha cambiado en los últimos 30 días.",
            "Il tuo rango globale in osu! e come è cambiato negli ultimi 30 giorni.",
        ],
    ),
    (
        "Your own stack of widgets in one slot: pick them in its settings, scroll to flip, click to open the page's panel. Shows Now Playing on its own when music starts.",
        [
            "Dein eigener Widget-Stapel auf einem Platz: wähle sie in den Einstellungen, scrolle zum Blättern, klicke, um das Panel der Seite zu öffnen. Zeigt „Aktuelle Wiedergabe“ von selbst, wenn Musik startet.",
            "Tu propia pila de widgets en un solo hueco: elígelos en sus ajustes, desplázate para pasarlos, haz clic para abrir el panel de la página. Muestra «Reproduciendo» por sí sola cuando empieza la música.",
            "La tua pila di widget in un solo spazio: sceglili nelle impostazioni, scorri per sfogliarli, fai clic per aprire il pannello della pagina. Mostra «In riproduzione» da sola quando parte la musica.",
        ],
    ),
    (
        "Your pageviews over 14 days from PostHog, with the week's total and its change.",
        [
            "Deine Seitenaufrufe über 14 Tage laut PostHog, mit Wochensumme und Veränderung.",
            "Tus páginas vistas durante 14 días según PostHog, con el total de la semana y su variación.",
            "Le tue visualizzazioni di pagina in 14 giorni secondo PostHog, con il totale della settimana e la sua variazione.",
        ],
    ),
    (
        "Your site's daily visitors over 14 days, with the week's total and its change.",
        [
            "Die täglichen Besucher deiner Website über 14 Tage, mit Wochensumme und Veränderung.",
            "Los visitantes diarios de tu sitio durante 14 días, con el total de la semana y su variación.",
            "I visitatori giornalieri del tuo sito in 14 giorni, con il totale della settimana e la sua variazione.",
        ],
    ),
    (
        "Your whole day on one line: hours by kind of app, focus rounds, meetings, sunrise and sunset.",
        [
            "Dein ganzer Tag auf einer Linie: Stunden nach App-Art, Fokusrunden, Termine, Sonnenauf- und -untergang.",
            "Todo tu día en una línea: horas por tipo de app, rondas de concentración, reuniones, amanecer y atardecer.",
            "Tutta la tua giornata su una linea: ore per tipo di app, sessioni di concentrazione, riunioni, alba e tramonto.",
        ],
    ),
    (
        "all time",
        ["gesamter Zeitraum", "desde el principio", "dall'inizio"],
    ),
    ("clicks", ["klicks", "clics", "clic"]),
    (
        "clicks · 7 days",
        ["Klicks · 7 Tage", "clics · 7 días", "clic · 7 giorni"],
    ),
    ("command", ["Befehl", "comando", "comando"]),
    (
        "eu.game-server.net or 203.0.113.7",
        [
            "eu.game-server.net oder 203.0.113.7",
            "eu.servidor-de-juego.net o 203.0.113.7",
            "eu.server-di-gioco.net o 203.0.113.7",
        ],
    ),
    ("events", ["termine", "eventos", "eventi"]),
    ("followers", ["follower", "seguidores", "follower"]),
    ("free", ["frei", "libre", "liberi"]),
    (
        "github.com > Settings > Developer settings > Tokens, with the notifications scope.",
        [
            "github.com > Settings > Developer settings > Tokens, mit dem Scope notifications.",
            "github.com > Settings > Developer settings > Tokens, con el ámbito notifications.",
            "github.com > Settings > Developer settings > Tokens, con l'ambito notifications.",
        ],
    ),
    ("hidden", ["ausgeblendet", "ocultos", "nascosti"]),
    ("idle", ["inaktiv", "inactiva", "inattivo"]),
    ("in {} h", ["in {} Std.", "en {} h", "tra {} h"]),
    ("in {} min", ["in {} Min.", "en {} min", "tra {} min"]),
    (
        "no match",
        [
            "kein Treffer",
            "sin coincidencias",
            "nessuna corrispondenza",
        ],
    ),
    ("now", ["jetzt", "ahora", "adesso"]),
    ("on the PC", ["auf dem PC", "en el PC", "sul PC"]),
    ("online", ["online", "en línea", "online"]),
    (
        "osu! Profile",
        ["osu!-Profil", "Perfil de osu!", "Profilo osu!"],
    ),
    ("osu! Rank", ["osu!-Rang", "Rango de osu!", "Rango osu!"]),
    (
        "osu! Recent Plays",
        [
            "Letzte osu!-Plays",
            "Jugadas recientes de osu!",
            "Giocate recenti osu!",
        ],
    ),
    (
        "osu! Top Plays",
        [
            "osu!-Bestleistungen",
            "Mejores jugadas de osu!",
            "Migliori giocate osu!",
        ],
    ),
    (
        "osu! user name",
        [
            "osu!-Benutzername",
            "Nombre de usuario de osu!",
            "Nome utente osu!",
        ],
    ),
    (
        "osu.ppy.sh > Settings > OAuth > New OAuth Application (the callback URL can stay empty). Shared by all osu! widgets.",
        [
            "osu.ppy.sh > Settings > OAuth > New OAuth Application (die Callback-URL kann leer bleiben). Gilt für alle osu!-Widgets.",
            "osu.ppy.sh > Settings > OAuth > New OAuth Application (la URL de retorno puede quedar vacía). Se comparte con todos los widgets de osu!.",
            "osu.ppy.sh > Settings > OAuth > New OAuth Application (l'URL di callback può restare vuoto). Condiviso da tutti i widget osu!.",
        ],
    ),
    (
        "pageviews",
        [
            "Seitenaufrufe",
            "vistas de página",
            "visualizzazioni di pagina",
        ],
    ),
    ("per day", ["pro Tag", "por día", "al giorno"]),
    ("per hour", ["pro Stunde", "por hora", "all'ora"]),
    ("per week", ["pro Woche", "por semana", "a settimana"]),
    ("reset", ["zurückgesetzt", "reinicio", "reimpostato"]),
    ("streak", ["serie", "racha", "serie"]),
    ("users", ["Nutzer", "usuarios", "utenti"]),
    (
        "users in total",
        ["Nutzer insgesamt", "usuarios en total", "utenti in totale"],
    ),
    ("visitors", ["Besucher", "visitantes", "visitatori"]),
    ("week", ["woche", "semana", "settimana"]),
    ("yourname", ["deinname", "tunombre", "tuonome"]),
    (
        "{} asked to slow down · retrying later",
        [
            "{} bittet um weniger Anfragen · neuer Versuch später",
            "{} pide reducir el ritmo · reintentando más tarde",
            "{} chiede di rallentare · nuovo tentativo più tardi",
        ],
    ),
    (
        "{} couldn't find that account",
        [
            "{} findet dieses Konto nicht",
            "{} no encuentra esa cuenta",
            "{} non trova quell'account",
        ],
    ),
    ("{} days", ["{} Tage", "{} días", "{} giorni"]),
    (
        "{} days ago",
        ["vor {} Tagen", "hace {} días", "{} giorni fa"],
    ),
    ("{} free", ["{} frei", "{} libres", "{} liberi"]),
    ("{} hours", ["{} Stunden", "{} horas", "{} ore"]),
    (
        "{} in 2 weeks",
        ["{} in 2 Wochen", "{} en 2 semanas", "{} in 2 settimane"],
    ),
    (
        "{} in 30 days",
        ["{} in 30 Tagen", "{} en 30 días", "{} in 30 giorni"],
    ),
    (
        "{} in the drop",
        ["{} im Tropfen", "{} en la gota", "{} nella goccia"],
    ),
    (
        "{} in {}",
        ["{} spielt {}", "{} juega {}", "{} sta giocando a {}"],
    ),
    (
        "{} is having trouble · retrying",
        [
            "{} hat Probleme · neuer Versuch",
            "{} tiene problemas · reintentando",
            "{} ha dei problemi · nuovo tentativo",
        ],
    ),
    ("{} left", ["noch {}", "Quedan {}", "{} rimanenti"]),
    ("{} loss", ["{} Verlust", "{} de pérdida", "{} di perdita"]),
    ("{} min ago", ["vor {} Min.", "hace {} min", "{} min fa"]),
    ("{} of {}", ["{} von {}", "{} de {}", "{} su {}"]),
    ("{} online", ["{} online", "{} en línea", "{} online"]),
    (
        "{} since start",
        ["{} seit Beginn", "{} desde el inicio", "{} da inizio"],
    ),
    (
        "{} used of {}",
        ["{} von {} belegt", "{} usados de {}", "{} usati su {}"],
    ),
    ("{}d ago", ["vor {} T.", "hace {} d", "{} g fa"]),
    ("{}h ago", ["vor {} Std.", "hace {} h", "{} h fa"]),
    ("{}m ago", ["vor {} Min.", "hace {} min", "{} min fa"]),
    ("{}s ago", ["vor {} s", "hace {} s", "{} s fa"]),
];

#[cfg(test)]
mod tests {
    use super::TABLE;

    #[test]
    fn sorted_for_the_binary_search() {
        assert!(TABLE.windows(2).all(|w| w[0].0 < w[1].0));
    }

    #[test]
    fn values_keep_their_places() {
        for (en, tr) in TABLE {
            for t in tr {
                assert_eq!(en.matches("{}").count(), t.matches("{}").count(), "{en}");
            }
        }
    }
}
