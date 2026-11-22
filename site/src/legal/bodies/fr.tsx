// TODO(legal review): machine-assisted translation, to be reviewed by a lawyer or professional translator before publication. The English text prevails.
/**
 * The legal texts in French. Same sections, same values from details.ts as the
 * English reference (en.tsx); section titles come from the site dictionary (legal.toc).
 */
import { CHECKOUT_PROVIDER, HOST, REFUND_DAYS, SELLER } from "../details";
import { PRICE } from "../../data";
import { Section, V, type LegalToc } from "../parts";

export default function Body({ toc }: { toc: LegalToc }) {
  return (
    <>
    <Section id="imprint" title={toc.imprint}>
      <p>
        Ce site et l’application Glint sont édités par <V>{SELLER.name}</V>, <V>{SELLER.status}</V>, <V>{SELLER.address}</V>.
      </p>
      <ul>
        <li>
          E-mail : <V>{SELLER.email}</V>
        </li>
        <li>
          Immatriculation : <V>{SELLER.registration}</V>
        </li>
        <li>
          TVA : <V>{SELLER.vat}</V>
        </li>
        <li>
          Directeur de la publication : <V>{SELLER.director}</V>
        </li>
      </ul>
      <p>
        Hébergement : <V>{HOST.name}</V>, <V>{HOST.address}</V>, <V>{HOST.contact}</V>.
      </p>
      <p>
        Glint n’est pas affilié à Apple Inc. ni à Microsoft Corporation. Windows est une marque de Microsoft Corporation. Glint est compatible avec Wallpaper Engine, mais n'est ni affilié à ses éditeurs ni approuvé par eux ; Wallpaper Engine est une marque de son propriétaire. Les noms et icônes d’applications présentés sur ce
        site appartiennent à leurs propriétaires et illustrent l’apparence du dock.
      </p>
    </Section>

    <Section id="terms" title={toc.terms}>
      <p>Les présentes conditions s’appliquent à chaque achat de Glint Pro. En achetant, vous les acceptez.</p>
      <h3>Ce que vous achetez</h3>
      <p>
        Glint est gratuit au téléchargement et à l’utilisation. Glint Pro est une clé de licence à vie qui débloque chaque widget, chaque style de dock et chaque couleur
        d’accent de l’application, sous Windows 11. Il s’agit d’un produit numérique livré par e-mail ; rien n’est expédié.
      </p>
      <h3>Prix et paiement</h3>
      <p>
        Pro coûte {PRICE}, payé une seule fois. Il n’y a pas d’abonnement. Le prix final, incluant la TVA éventuellement due dans votre pays, est affiché avant le paiement. Le
        paiement est assuré par <V>{CHECKOUT_PROVIDER.name}</V>, qui agit en tant que revendeur (Merchant of Record) : il vend la licence en son nom propre, encaisse le
        paiement et gère les taxes et les factures. Ses propres conditions s’appliquent au paiement.
      </p>
      <h3>Livraison</h3>
      <p>
        Votre clé de licence est envoyée à l’adresse e-mail indiquée lors du paiement, immédiatement après celui-ci. Collez-la dans les Paramètres de Glint pour débloquer Pro ;
        aucune réinstallation n’est nécessaire.
      </p>
      <h3>Mises à jour</h3>
      <p>Pro inclut toutes les mises à jour futures de l’application, sans frais supplémentaires, tant que Glint est proposé.</p>
      <h3>Garantie légale de conformité</h3>
      <p>
        Glint doit fonctionner comme décrit sur ce site. Si ce n’est pas le cas, vous avez droit à une mise en conformité, à une réduction de prix ou à un remboursement, en
        vertu des règles européennes sur les contenus numériques (Directive (UE) 2019/770) telles que transposées dans votre pays. Écrivez à <V>{SELLER.email}</V>.
      </p>
      <h3>Litiges</h3>
      <p>
        Contactez-nous d’abord à <V>{SELLER.email}</V> ; la plupart des problèmes y sont réglés. Sinon, les consommateurs peuvent recourir gratuitement au médiateur de la
        consommation <V>{SELLER.mediator}</V>. Les présentes conditions sont régies par le droit <V>{SELLER.law}</V>. Si vous êtes consommateur et résidez dans un autre pays de
        l’UE, vous conservez la protection des dispositions impératives de votre pays de résidence, et vous pouvez saisir ses tribunaux.
      </p>
    </Section>

    <Section id="withdrawal" title={toc.withdrawal}>
      <p>
        En tant que consommateur dans l’UE, vous disposez en principe de 14 jours pour vous rétracter d’un achat en ligne. Pour un contenu numérique fourni immédiatement, ce
        droit prend fin dès le début de l’exécution, si vous avez demandé un accès immédiat et reconnu que vous perdez ainsi votre droit de rétractation (Directive 2011/83/UE,
        art. 16(m)). Lors du paiement, il vous est demandé de confirmer ces deux points, afin que votre clé puisse être envoyée immédiatement : une fois la clé livrée, le droit
        légal de rétractation ne s’applique plus.
      </p>
      <p>
        Néanmoins, si Pro ne vous convient pas, écrivez à <V>{SELLER.email}</V> dans les <V>{REFUND_DAYS}</V> jours suivant votre achat et vous obtiendrez un remboursement
        intégral, sans justification. Votre clé est alors désactivée.
      </p>
    </Section>

    <Section id="privacy" title={toc.privacy}>
      <p>
        Le responsable du traitement des données personnelles décrites ici est <V>{SELLER.name}</V>, <V>{SELLER.address}</V>, <V>{SELLER.email}</V>. Nous ne collectons que le
        strict nécessaire.
      </p>
      <h3>Sur ce site</h3>
      <ul>
        <li>Aucun compte, aucune mesure d’audience, aucune publicité et aucun suivi. Les polices sont servies depuis ce site, et non depuis un tiers.</li>
        <li>
          Notre hébergeur conserve des journaux techniques (adresse IP, date, page demandée) à des fins de sécurité, pendant une courte durée. Base juridique : notre intérêt
          légitime à assurer la sécurité du site (RGPD, art. 6, §1, f)).
        </li>
        <li>
          Les widgets en direct de la page d’accueil exécutent le code réel de l’application dans votre navigateur. Le widget Horloge et météo demande la météo à Open-Meteo
          (open-meteo.com), ce qui signifie que votre navigateur lui transmet votre adresse IP. Rien ne nous parvient.
        </li>
      </ul>
      <h3>Lors de l’achat de Pro</h3>
      <p>
        <V>{CHECKOUT_PROVIDER.name}</V> collecte votre nom, votre adresse e-mail, votre pays de facturation et vos données de paiement pour traiter le paiement, en tant que
        responsable de traitement indépendant, selon sa propre politique (<V>{CHECKOUT_PROVIDER.privacy}</V>). Nous recevons votre adresse e-mail, la clé de licence délivrée et
        les détails de la commande, pour vous livrer la clé, vous aider si vous la perdez et remplir nos obligations comptables. Bases juridiques : exécution du contrat et
        obligations légales (RGPD, art. 6, §1, b) et c)). Les justificatifs de commande sont conservés aussi longtemps que la loi l’exige (10 ans pour la comptabilité en France) ;
        les e-mails d’assistance, pendant 3 ans après notre dernier échange.
      </p>
      <h3>Dans l’application</h3>
      <p>
        Glint fonctionne sur votre PC et y conserve votre disposition et vos paramètres. Il ne contacte des services extérieurs que pour les fonctions que vous activez (par
        exemple une localisation météo ou un service que vous connectez à un widget), et vérifie la présence de mises à jour sur GitHub. Les clés que vous saisissez pour ces
        services sont stockées dans le Gestionnaire d’identification Windows de votre PC et ne nous sont jamais transmises.
      </p>
      <h3>Vos droits</h3>
      <p>
        Vous pouvez demander l’accès à vos données, leur rectification ou leur effacement, en demander la limitation ou vous opposer à leur utilisation, et en obtenir une copie
        dans un format portable, en écrivant à <V>{SELLER.email}</V>. Vous pouvez aussi introduire une réclamation auprès de <V>{SELLER.dpa}</V>.
      </p>
    </Section>

    <Section id="cookies" title={toc.cookies}>
      <p>
        Ce site ne dépose aucun cookie. Les widgets en direct peuvent conserver leur propre état dans le stockage local de votre navigateur (par exemple un minuteur de
        concentration en cours) dès que vous les utilisez ; ces données restent sur votre appareil et vous pouvez les effacer à tout moment depuis votre navigateur.
      </p>
    </Section>
    </>
  );
}
