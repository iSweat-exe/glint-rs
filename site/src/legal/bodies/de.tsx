// TODO(legal review): machine-assisted translation, to be reviewed by a lawyer or professional translator before publication. The English text prevails.
/**
 * The legal texts in German. Same sections, same ids and same values from
 * details.ts as en.tsx; section titles come from the site dictionary (legal.toc).
 */
import { CHECKOUT_PROVIDER, HOST, REFUND_DAYS, SELLER } from "../details";
import { PRICE } from "../../data";
import { Section, V, type LegalToc } from "../parts";

export default function Body({ toc }: { toc: LegalToc }) {
  return (
    <>
    <Section id="imprint" title={toc.imprint}>
      <p>
        Diese Website und die App Glint werden veröffentlicht von <V>{SELLER.name}</V>, <V>{SELLER.status}</V>, <V>{SELLER.address}</V>.
      </p>
      <ul>
        <li>
          E-Mail: <V>{SELLER.email}</V>
        </li>
        <li>
          Registrierung: <V>{SELLER.registration}</V>
        </li>
        <li>
          USt-IdNr.: <V>{SELLER.vat}</V>
        </li>
        <li>
          Verantwortlich für den Inhalt: <V>{SELLER.director}</V>
        </li>
      </ul>
      <p>
        Hosting: <V>{HOST.name}</V>, <V>{HOST.address}</V>, <V>{HOST.contact}</V>.
      </p>
      <p>
        Glint ist nicht mit Apple Inc. oder Microsoft Corporation verbunden. Windows ist eine Marke der Microsoft Corporation. Glint ist mit Wallpaper Engine kompatibel, steht aber in keiner Verbindung zu dessen Herstellern und wird von ihnen nicht unterstützt; Wallpaper Engine ist eine Marke ihres Inhabers. Auf dieser Website gezeigte App-Namen und
        Symbole gehören ihren jeweiligen Eigentümern und dienen nur dazu, zu veranschaulichen, wie das Dock aussieht.
      </p>
    </Section>

    <Section id="terms" title={toc.terms}>
      <p>Diese Bedingungen gelten für jeden Kauf von Glint Pro. Mit dem Kauf akzeptieren Sie sie.</p>
      <h3>Was Sie kaufen</h3>
      <p>
        Glint kann kostenlos heruntergeladen und genutzt werden. Glint Pro ist ein lebenslanger Lizenzschlüssel, der in der App unter Windows 11 jedes Widget, jeden
        Dock-Stil und jede Akzentfarbe freischaltet. Es handelt sich um ein digitales Produkt, das per E-Mail geliefert wird; es wird nichts versendet.
      </p>
      <h3>Preis und Zahlung</h3>
      <p>
        Pro kostet {PRICE}, einmalig zu zahlen. Es fällt kein Abo an. Der endgültige Preis einschließlich der in Ihrem Land anfallenden Umsatzsteuer wird vor der Zahlung
        angezeigt. Die Zahlung wird von <V>{CHECKOUT_PROVIDER.name}</V> abgewickelt, das als Händler im eigenen Namen (Merchant of Record) auftritt: Es verkauft die Lizenz in
        eigenem Namen, nimmt die Zahlung entgegen und übernimmt Steuern und Rechnungsstellung. Für die Zahlung gelten dessen eigene Bedingungen.
      </p>
      <h3>Lieferung</h3>
      <p>
        Ihr Lizenzschlüssel wird unmittelbar nach der Zahlung an die E-Mail-Adresse gesendet, die Sie an der Kasse angegeben haben. Fügen Sie ihn in den Einstellungen von
        Glint ein, um Pro freizuschalten; eine Neuinstallation ist nicht nötig.
      </p>
      <h3>Updates</h3>
      <p>Pro umfasst jedes künftige Update der App ohne Mehrkosten, solange Glint angeboten wird.</p>
      <h3>Gesetzliche Vertragsmäßigkeit</h3>
      <p>
        Glint muss so funktionieren, wie es auf dieser Website beschrieben ist. Tut es das nicht, haben Sie nach den EU-Vorschriften für digitale Inhalte (Richtlinie (EU)
        2019/770) in der jeweiligen Umsetzung in Ihrem Land Anspruch auf Herstellung der Vertragsmäßigkeit, auf eine Preisminderung oder auf eine Rückerstattung. Schreiben Sie
        an <V>{SELLER.email}</V>.
      </p>
      <h3>Streitigkeiten</h3>
      <p>
        Bitte wenden Sie sich zunächst an <V>{SELLER.email}</V>; die meisten Probleme lassen sich dort lösen. Falls nicht, können sich Verbraucherinnen und Verbraucher
        kostenlos an die Verbraucherschlichtungsstelle <V>{SELLER.mediator}</V> wenden. Für diese Bedingungen gilt das Recht von <V>{SELLER.law}</V>. Wenn Sie Verbraucher mit
        Wohnsitz in einem anderen EU-Land sind, bleibt Ihnen der Schutz der zwingenden Vorschriften Ihres Wohnsitzlandes erhalten, und Sie können Ansprüche vor dessen Gerichten
        geltend machen.
      </p>
    </Section>

    <Section id="withdrawal" title={toc.withdrawal}>
      <p>
        Als Verbraucher in der EU haben Sie bei einem Online-Kauf grundsätzlich 14 Tage Widerrufsrecht. Bei digitalen Inhalten, die sofort bereitgestellt werden, endet dieses
        Recht, sobald die Bereitstellung begonnen hat, wenn Sie ausdrücklich den sofortigen Zugang verlangt und bestätigt haben, dass Sie dadurch Ihr Widerrufsrecht verlieren
        (Richtlinie 2011/83/EU, Art. 16 lit. m). An der Kasse werden Sie gebeten, beides zu bestätigen, damit Ihr Schlüssel sofort versendet werden kann: Sobald der Schlüssel
        geliefert ist, besteht das gesetzliche Widerrufsrecht nicht mehr.
      </p>
      <p>
        Wenn Pro dennoch nicht zu Ihnen passt, schreiben Sie innerhalb von <V>{REFUND_DAYS}</V> Tagen nach Ihrem Kauf an <V>{SELLER.email}</V>, und Sie erhalten eine
        vollständige Rückerstattung, ohne Fragen. Ihr Schlüssel wird dann deaktiviert.
      </p>
    </Section>

    <Section id="privacy" title={toc.privacy}>
      <p>
        Verantwortlicher für die hier beschriebenen personenbezogenen Daten ist <V>{SELLER.name}</V>, <V>{SELLER.address}</V>, <V>{SELLER.email}</V>. Wir erheben so wenig
        Daten wie möglich.
      </p>
      <h3>Auf dieser Website</h3>
      <ul>
        <li>Kein Konto, keine Analyse, keine Werbung und kein Tracking. Schriften werden von dieser Website ausgeliefert, nicht von einem Drittanbieter.</li>
        <li>
          Unser Hoster speichert technische Protokolle (IP-Adresse, Datum, aufgerufene Seite) für kurze Zeit zur Sicherheit. Rechtsgrundlage: unser berechtigtes Interesse
          an der Sicherheit der Website (DSGVO Art. 6 Abs. 1 lit. f).
        </li>
        <li>
          Die Live-Widgets auf der Startseite führen den echten App-Code in Ihrem Browser aus. Das Widget Uhr & Wetter fragt bei Open-Meteo (open-meteo.com) das Wetter ab,
          wozu Ihr Browser dort Ihre IP-Adresse übermittelt. Bei uns kommt nichts an.
        </li>
      </ul>
      <h3>Wenn Sie Pro kaufen</h3>
      <p>
        <V>{CHECKOUT_PROVIDER.name}</V> erhebt Ihren Namen, Ihre E-Mail-Adresse, Ihr Rechnungsland und Ihre Zahlungsdaten zur Abwicklung der Zahlung als eigenständig
        Verantwortlicher nach seiner eigenen Datenschutzerklärung (<V>{CHECKOUT_PROVIDER.privacy}</V>). Wir erhalten Ihre E-Mail-Adresse, den ausgestellten Lizenzschlüssel und
        die Bestelldaten, um Ihnen den Schlüssel zuzustellen, Ihnen bei Verlust zu helfen und unseren buchhalterischen Pflichten nachzukommen. Rechtsgrundlagen: Erfüllung
        des Vertrags und unsere gesetzlichen Pflichten (DSGVO Art. 6 Abs. 1 lit. b und c). Bestellunterlagen werden so lange aufbewahrt, wie es das Gesetz verlangt
        (in Frankreich 10 Jahre für die Buchführung); Supportanfragen per E-Mail 3 Jahre nach unserem letzten Kontakt.
      </p>
      <h3>In der App</h3>
      <p>
        Glint läuft auf Ihrem PC und bewahrt dort Ihr Layout und Ihre Einstellungen auf. Es kontaktiert externe Dienste nur für Funktionen, die Sie einschalten (etwa einen
        Wetterstandort oder einen Dienst, den Sie mit einem Widget verbinden), und prüft auf GitHub, ob Updates verfügbar sind. Schlüssel, die Sie für diese Dienste eingeben,
        werden in der Windows-Anmeldeinformationsverwaltung auf Ihrem PC gespeichert und nie an uns übermittelt.
      </p>
      <h3>Ihre Rechte</h3>
      <p>
        Sie können per E-Mail an <V>{SELLER.email}</V> Auskunft über Ihre Daten verlangen, deren Berichtigung oder Löschung fordern, die Verarbeitung einschränken oder
        dagegen Widerspruch einlegen sowie die Herausgabe in einem übertragbaren Format verlangen. Außerdem können Sie sich bei <V>{SELLER.dpa}</V> beschweren.
      </p>
    </Section>

    <Section id="cookies" title={toc.cookies}>
      <p>
        Diese Website setzt keine Cookies. Die Live-Widgets können, sobald Sie sie nutzen, ihren eigenen Zustand im lokalen Speicher Ihres Browsers ablegen (etwa einen
        laufenden Fokus-Timer); er bleibt auf Ihrem Gerät, und Sie können ihn jederzeit über Ihren Browser löschen.
      </p>
    </Section>
    </>
  );
}
