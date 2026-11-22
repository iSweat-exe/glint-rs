// TODO(legal review): machine-assisted translation, to be reviewed by a lawyer or professional translator before publication. The English text prevails.
/**
 * The legal texts in Spanish (Spain). Same sections and same values from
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
        Este sitio y la aplicación Glint son publicados por <V>{SELLER.name}</V>, <V>{SELLER.status}</V>, <V>{SELLER.address}</V>.
      </p>
      <ul>
        <li>
          Correo electrónico: <V>{SELLER.email}</V>
        </li>
        <li>
          Registro: <V>{SELLER.registration}</V>
        </li>
        <li>
          IVA: <V>{SELLER.vat}</V>
        </li>
        <li>
          Responsable de la publicación: <V>{SELLER.director}</V>
        </li>
      </ul>
      <p>
        Alojamiento: <V>{HOST.name}</V>, <V>{HOST.address}</V>, <V>{HOST.contact}</V>.
      </p>
      <p>
        Glint no está afiliado a Apple Inc. ni a Microsoft Corporation. Windows es una marca registrada de Microsoft Corporation. Glint es compatible con Wallpaper Engine, pero no está afiliado a sus creadores ni cuenta con su respaldo; Wallpaper Engine es una marca de su titular. Los nombres e iconos de las aplicaciones que
        aparecen en este sitio pertenecen a sus titulares y sirven únicamente para ilustrar el aspecto del dock.
      </p>
    </Section>

    <Section id="terms" title={toc.terms}>
      <p>Estas condiciones se aplican a cada compra de Glint Pro. Al comprar, las aceptas.</p>
      <h3>Qué compras</h3>
      <p>
        Glint es gratuito para descargar y usar. Glint Pro es una clave de licencia de por vida que desbloquea, en Windows 11, todos los widgets, todos los estilos de dock y
        todos los colores de acento de la aplicación. Es un producto digital entregado por correo electrónico; no se envía nada físicamente.
      </p>
      <h3>Precio y pago</h3>
      <p>
        Pro cuesta {PRICE}, pagado una vez. No hay suscripción. El precio final, incluido el IVA que corresponda en tu país, se muestra antes de pagar. El pago lo gestiona{" "}
        <V>{CHECKOUT_PROVIDER.name}</V>, que actúa como revendedor (Merchant of Record): vende la licencia en su propio nombre, cobra el pago y se encarga de los impuestos y las
        facturas. Sus propias condiciones se aplican al pago.
      </p>
      <h3>Entrega</h3>
      <p>
        Tu clave de licencia se envía a la dirección de correo electrónico que indiques al pagar, inmediatamente después del pago. Introdúcela en los Ajustes de Glint para
        desbloquear Pro; no es necesario reinstalar.
      </p>
      <h3>Actualizaciones</h3>
      <p>Pro incluye todas las futuras actualizaciones de la aplicación, sin coste adicional, mientras Glint siga ofreciéndose.</p>
      <h3>Garantía legal de conformidad</h3>
      <p>
        Glint debe funcionar tal como se describe en este sitio. Si no lo hace, tienes derecho a que se restablezca la conformidad, a una reducción del precio o a un reembolso,
        conforme a las normas de la UE sobre contenidos digitales (Directiva (UE) 2019/770) tal como se aplican en tu país. Escribe a <V>{SELLER.email}</V>.
      </p>
      <h3>Reclamaciones</h3>
      <p>
        Contacta primero con nosotros en <V>{SELLER.email}</V>; la mayoría de los problemas se resuelven así. Si no es así, los consumidores pueden acudir, sin coste, al mediador
        de consumo <V>{SELLER.mediator}</V>. Estas condiciones se rigen por la legislación de <V>{SELLER.law}</V>. Si eres consumidor y resides en otro país de la UE, mantienes
        la protección de las normas imperativas de tu país de residencia, y puedes presentar una demanda ante sus tribunales.
      </p>
    </Section>

    <Section id="withdrawal" title={toc.withdrawal}>
      <p>
        Como consumidor en la UE, normalmente dispones de 14 días para desistir de una compra en línea. En el caso de contenidos digitales suministrados de inmediato, este
        derecho se extingue una vez iniciada la prestación, si has solicitado el acceso inmediato y reconocido que pierdes el derecho de desistimiento (Directiva 2011/83/UE,
        art. 16 m)). Al pagar se te pide que confirmes ambas cosas, para que tu clave pueda enviarse de inmediato: una vez entregada la clave, el derecho legal de desistimiento
        deja de aplicarse.
      </p>
      <p>
        Aun así, si Pro no te convence, escribe a <V>{SELLER.email}</V> dentro de los <V>{REFUND_DAYS}</V> días siguientes a tu compra y recibirás un reembolso íntegro, sin
        preguntas. Tu clave quedará entonces desactivada.
      </p>
    </Section>

    <Section id="privacy" title={toc.privacy}>
      <p>
        El responsable del tratamiento de los datos personales aquí descritos es <V>{SELLER.name}</V>, <V>{SELLER.address}</V>, <V>{SELLER.email}</V>. Recogemos lo mínimo posible.
      </p>
      <h3>En este sitio</h3>
      <ul>
        <li>Sin cuenta, sin analítica, sin publicidad y sin rastreo. Las fuentes tipográficas se sirven desde este sitio, no desde un tercero.</li>
        <li>
          Nuestro alojamiento conserva registros técnicos (dirección IP, fecha, página solicitada) por motivos de seguridad, durante un periodo breve. Base jurídica: nuestro
          interés legítimo en mantener el sitio seguro (RGPD art. 6.1.f).
        </li>
        <li>
          Los widgets en vivo de la página de inicio ejecutan el código real de la aplicación en tu navegador. El widget Reloj y tiempo consulta el tiempo a Open-Meteo
          (open-meteo.com), lo que significa que tu navegador le envía tu dirección IP. Nada llega a nosotros.
        </li>
      </ul>
      <h3>Cuando compras Pro</h3>
      <p>
        <V>{CHECKOUT_PROVIDER.name}</V> recoge tu nombre, correo electrónico, país de facturación y datos de pago para tramitar el pago, como responsable independiente y con
        arreglo a su propia política (<V>{CHECKOUT_PROVIDER.privacy}</V>). Nosotros recibimos tu correo electrónico, la clave de licencia emitida y los datos del pedido, para
        entregarte la clave, ayudarte si la pierdes y cumplir nuestras obligaciones contables. Bases jurídicas: la ejecución del contrato y nuestras obligaciones legales (RGPD
        art. 6.1.b y c). Los registros de pedidos se conservan durante el tiempo que exija la ley (10 años por motivos contables en Francia); los correos de soporte, durante 3 años
        después de nuestro último intercambio.
      </p>
      <h3>En la aplicación</h3>
      <p>
        Glint funciona en tu PC y guarda allí tu disposición y tus ajustes. Solo contacta con servicios externos para las funciones que actives (por ejemplo, una ubicación para el
        tiempo o un servicio que conectes a un widget), y comprueba GitHub por si hay actualizaciones. Las claves que introduces para esos servicios se guardan en el Administrador
        de credenciales de Windows de tu PC y nunca se nos envían.
      </p>
      <h3>Tus derechos</h3>
      <p>
        Puedes solicitar acceder a tus datos, rectificarlos o suprimirlos, limitar u oponerte a su uso, y recibirlos en un formato portable, escribiendo a <V>{SELLER.email}</V>.
        También puedes presentar una reclamación ante <V>{SELLER.dpa}</V>.
      </p>
    </Section>

    <Section id="cookies" title={toc.cookies}>
      <p>
        Este sitio no instala cookies. Los widgets en vivo pueden guardar su propio estado en el almacenamiento local de tu navegador (por ejemplo, un temporizador de enfoque en
        marcha) una vez que los uses; ese estado permanece en tu dispositivo y puedes borrarlo desde tu navegador en cualquier momento.
      </p>
    </Section>
    </>
  );
}
