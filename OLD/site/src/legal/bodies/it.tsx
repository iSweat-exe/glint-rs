// TODO(legal review): machine-assisted translation, to be reviewed by a lawyer or professional translator before publication. The English text prevails.
/**
 * Testi legali in italiano. Stessa struttura e stessi valori di en.tsx (fonte: details.ts);
 * i titoli delle sezioni arrivano dal dizionario del sito (legal.toc).
 */
import { CHECKOUT_PROVIDER, HOST, REFUND_DAYS, SELLER } from "../details";
import { PRICE } from "../../data";
import { Section, V, type LegalToc } from "../parts";

export default function Body({ toc }: { toc: LegalToc }) {
  return (
    <>
    <Section id="imprint" title={toc.imprint}>
      <p>
        Questo sito e l'app Glint sono pubblicati da <V>{SELLER.name}</V>, <V>{SELLER.status}</V>, <V>{SELLER.address}</V>.
      </p>
      <ul>
        <li>
          Email: <V>{SELLER.email}</V>
        </li>
        <li>
          Registrazione: <V>{SELLER.registration}</V>
        </li>
        <li>
          Partita IVA: <V>{SELLER.vat}</V>
        </li>
        <li>
          Direttore della pubblicazione: <V>{SELLER.director}</V>
        </li>
      </ul>
      <p>
        Hosting: <V>{HOST.name}</V>, <V>{HOST.address}</V>, <V>{HOST.contact}</V>.
      </p>
      <p>
        Glint non è affiliato ad Apple Inc. o Microsoft Corporation. Windows è un marchio di Microsoft Corporation. Glint è compatibile con Wallpaper Engine, ma non è affiliato ai suoi autori né approvato da loro; Wallpaper Engine è un marchio del rispettivo titolare. I nomi e le icone delle app mostrati su questo sito appartengono
        ai rispettivi titolari e servono solo a illustrare l'aspetto del dock.
      </p>
    </Section>

    <Section id="terms" title={toc.terms}>
      <p>Le presenti condizioni si applicano a ogni acquisto di Glint Pro. Acquistando, le accetti.</p>
      <h3>Cosa si acquista</h3>
      <p>
        Glint può essere scaricato e utilizzato gratuitamente. Glint Pro è una chiave di licenza a vita che sblocca ogni widget, ogni stile del dock e ogni colore d'accento
        dell'app, su Windows 11. Si tratta di un prodotto digitale consegnato via email; nulla viene spedito.
      </p>
      <h3>Prezzo e pagamento</h3>
      <p>
        Pro costa {PRICE}, pagato una sola volta. Non è previsto alcun abbonamento. Il prezzo finale, comprensivo dell'IVA eventualmente dovuta nel tuo paese, è mostrato prima del
        pagamento. Il pagamento è gestito da{" "}
        <V>{CHECKOUT_PROVIDER.name}</V>, che agisce come rivenditore (Merchant of Record): vende la licenza in nome proprio, riscuote il pagamento e gestisce imposte e fatture.
        Per il pagamento si applicano le sue condizioni.
      </p>
      <h3>Consegna</h3>
      <p>
        La chiave di licenza viene inviata all'indirizzo email indicato al momento dell'acquisto, subito dopo il pagamento. Incollala nelle Impostazioni di Glint per sbloccare Pro;
        non è necessaria alcuna reinstallazione.
      </p>
      <h3>Aggiornamenti</h3>
      <p>Pro include ogni futuro aggiornamento dell'app, senza costi aggiuntivi, finché Glint sarà offerto.</p>
      <h3>Garanzia legale di conformità</h3>
      <p>
        Glint deve funzionare come descritto su questo sito. In caso contrario, hai diritto al ripristino della conformità, a una riduzione del prezzo o al rimborso, ai sensi delle
        norme UE sui contenuti digitali (Direttiva (UE) 2019/770) come recepite nel tuo paese. Scrivi a <V>{SELLER.email}</V>.
      </p>
      <h3>Controversie</h3>
      <p>
        Contattaci prima di tutto all'indirizzo <V>{SELLER.email}</V>: la maggior parte dei problemi si risolve così. In caso contrario, i consumatori possono rivolgersi,
        gratuitamente, all'organismo di mediazione per i consumatori <V>{SELLER.mediator}</V>. Le presenti condizioni sono disciplinate dalla legge di <V>{SELLER.law}</V>. Se sei un
        consumatore residente in un altro paese UE, conservi la tutela delle norme imperative del paese di residenza e puoi proporre un'azione davanti ai suoi giudici.
      </p>
    </Section>

    <Section id="withdrawal" title={toc.withdrawal}>
      <p>
        In qualità di consumatore nell'UE, normalmente hai 14 giorni per recedere da un acquisto online. Per i contenuti digitali forniti immediatamente, questo diritto cessa una
        volta iniziata la fornitura, se hai chiesto l'accesso immediato e hai riconosciuto di perdere il diritto di recesso (Direttiva 2011/83/UE, art. 16, lett. m)). Al momento
        dell'acquisto ti viene chiesto di confermare entrambe le cose, così che la tua chiave possa essere inviata subito: una volta consegnata la chiave, il diritto legale di recesso
        non si applica più.
      </p>
      <p>
        Anche così, se Pro non fa per te, scrivi a <V>{SELLER.email}</V> entro <V>{REFUND_DAYS}</V> giorni dall'acquisto e otterrai un rimborso completo, senza domande. La tua
        chiave viene quindi disattivata.
      </p>
    </Section>

    <Section id="privacy" title={toc.privacy}>
      <p>
        Il titolare del trattamento dei dati personali qui descritti è <V>{SELLER.name}</V>, <V>{SELLER.address}</V>, <V>{SELLER.email}</V>. Raccogliamo il minimo indispensabile.
      </p>
      <h3>Su questo sito</h3>
      <ul>
        <li>Nessun account, nessuna analisi, nessuna pubblicità e nessun tracciamento. I caratteri tipografici sono serviti da questo sito, non da terze parti.</li>
        <li>
          Il nostro host conserva log tecnici (indirizzo IP, data, pagina richiesta) per motivi di sicurezza, per un periodo limitato. Base giuridica: il nostro legittimo interesse a
          mantenere sicuro il sito (GDPR art. 6, par. 1, lett. f)).
        </li>
        <li>
          I widget dal vivo nella home page eseguono il codice reale dell'app nel tuo browser. Il widget Orologio e meteo chiede a Open-Meteo (open-meteo.com) le previsioni, il che
          significa che il tuo browser invia loro il tuo indirizzo IP. Nulla arriva a noi.
        </li>
      </ul>
      <h3>Quando acquisti Pro</h3>
      <p>
        <V>{CHECKOUT_PROVIDER.name}</V> raccoglie nome, email, paese di fatturazione e dati di pagamento per elaborare il pagamento, in qualità di titolare autonomo del trattamento,
        secondo la propria informativa (<V>{CHECKOUT_PROVIDER.privacy}</V>). Noi riceviamo la tua email, la chiave di licenza emessa e i dettagli dell'ordine, per consegnarti la
        chiave, assisterti in caso di smarrimento e adempiere ai nostri obblighi contabili. Basi giuridiche: esecuzione del contratto e obblighi di legge (GDPR art. 6, par. 1, lett. b)
        e c)). I dati d'ordine sono conservati per il tempo richiesto dalla legge (10 anni per la contabilità in Francia); le email di supporto per 3 anni dal nostro ultimo scambio.
      </p>
      <h3>Nell'app</h3>
      <p>
        Glint funziona sul tuo PC e vi conserva il tuo layout e le impostazioni. Contatta servizi esterni solo per le funzioni che attivi (ad esempio una località per il meteo o un
        servizio che colleghi a un widget), e controlla GitHub per gli aggiornamenti. Le chiavi che inserisci per tali servizi sono memorizzate nella Gestione credenziali di Windows
        sul tuo PC e non ci vengono mai inviate.
      </p>
      <h3>I tuoi diritti</h3>
      <p>
        Puoi chiedere di accedere ai tuoi dati, correggerli o cancellarli, di limitarne o opporti al trattamento e di riceverli in un formato portabile, scrivendo a{" "}
        <V>{SELLER.email}</V>. Puoi inoltre proporre reclamo a <V>{SELLER.dpa}</V>.
      </p>
    </Section>

    <Section id="cookies" title={toc.cookies}>
      <p>
        Questo sito non imposta alcun cookie. I widget dal vivo possono conservare il proprio stato nel local storage del tuo browser (ad esempio un timer di concentrazione in corso)
        una volta che li utilizzi; resta sul tuo dispositivo e puoi cancellarlo dal browser in qualsiasi momento.
      </p>
    </Section>
    </>
  );
}
