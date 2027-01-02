# Pulso Pixel: Travesía

Juego de naves en pixel art, hecho en Rust con macroquad. Corre en iPhone, iPad, Windows, Mac y en el
navegador. Cada partida es nueva: no se guarda progreso, y buena parte de lo que ves se construye con
lo que haces. Sale en español si el aparato está en español, y en inglés en los demás.

### ▶ [Jugar ahora en el navegador](https://d4v1d-19.github.io/adventure_pulse_game/)

| | |
|---|---|
| ![El duelo en la bahía](capturas/duelo.jpg) | ![La Hidra](capturas/hidra.jpg) |
| ![La Excavadora sale de un asteroide](capturas/excavadora.jpg) | ![El Leviatán](capturas/leviatan.jpg) |
| ![El Prisma rompe el cielo](capturas/prisma.jpg) | ![El Corazón](capturas/corazon.jpg) |
| ![Eliges con cuál de tus naves sigues](capturas/naves.jpg) | ![ECLIPSE y su agujero negro](capturas/eclipse.jpg) |
| ![El Corazón quiere ver si eres tan bueno sin poderes cósmicos](capturas/juicio.jpg) | ![Tu reverso, en la nave que te quitó](capturas/reverso.jpg) |
| ![Once sellos: un jefe por lugar antes del Corazón](capturas/sellos.jpg) | ![El Corazón trae de vuelta a la Hidra, corrupta](capturas/titere.jpg) |
| ![La realidad de una nave te llama](capturas/llamada.jpg) | ![Cosiendo las fallas de la Realidad A4](capturas/rescate.jpg) |
| ![En la Realidad 0 hay una nave detenida: dale cuerda](capturas/cuerda.jpg) | ![MINUTERA ya es tuya: el hangar pregunta si te vas en ella](capturas/minutera.jpg) |
| ![En la Realidad 1914, vuela en el ala de tu otra versión](capturas/ala.jpg) | ![En la Realidad A4 la nave está sin doblar](capturas/doblez.jpg) |

## Cómo jugarlo

**Windows y Mac.** Baja [`Pulso-Travesia-PC.zip`](descargas/Pulso-Travesia-PC.zip), descomprímelo y abre
el juego; no se instala. Windows tiene que ser de 64 bits y la Mac de chip Apple. La primera vez el
sistema avisa que el juego no está firmado: el `LEEME.txt` que viene adentro dice cómo abrirlo.

**iPhone y iPad.** Hace falta una Mac con Xcode. Rust no: las bibliotecas ya vienen compiladas.

1. Clona este repositorio y abre `iphone/PulsoTravesia-iOS/PulsoTravesia.xcodeproj`.
2. En *Signing & Capabilities* elige tu equipo. Si Xcode dice que el identificador no está disponible,
   cámbialo por uno tuyo.
3. Conecta el aparato, elígelo arriba y presiona ▶.

Con un Apple ID gratuito la app deja de abrir a los 7 días; para renovarla se conecta y se presiona ▶
otra vez. Los demás detalles están en [`iphone/LEEME.txt`](iphone/LEEME.txt).

**Navegador.** Abre <https://d4v1d-19.github.io/adventure_pulse_game/> en la computadora o en el
teléfono acostado. En el iPhone, desde Safari, *Compartir → Agregar a inicio* lo deja con su icono y a
pantalla completa, sin Mac y sin los 7 días. Después de abrirlo una vez con internet, también abre sin
conexión. La página sale de la rama `gh-pages` y por ahora tiene la versión 5.1 del juego; este código
es la 6.2.

Para correrlo desde tu copia, en la carpeta del repositorio:

```sh
python3 -m http.server -d web 8000
```

y abre <http://localhost:8000>.

**Entre dos.** Dos aparatos en el mismo WiFi, en cualquier combinación de iPhone, iPad, Windows y Mac,
con la misma versión del juego. La web no se mezcla con las apps: en la página se juega a solas o con
el compañero automático (CON UN ROBOT).

## Controles

| | Teléfono | Computadora |
|---|---|---|
| Mover | Arrastra el dedo en cualquier parte | WASD, flechas o arrastrar con el ratón |
| Disparar | Dispara sola | Dispara sola |
| Pulso (con la barra llena) | Segundo dedo o botón PULSO | Espacio o clic derecho |
| Definitiva (con el círculo lleno) | Su icono, abajo a la derecha | E |
| Cambiar de poder | El botón chico de al lado | C |
| Elegir tarjeta | Tócala | Clic o 1, 2, 3 |
| Elegir nave | Tócala dos veces, o NO CAMBIAR | Flechas y Enter, o Esc |
| Abrir el hangar, o volver a tu nave | En la pausa | V |
| Pausa | Botón II | P o Esc |

Solo el punto blanco del centro de la nave recibe daño. Pasar rozando las balas carga el Pulso.

## Qué hay en cada carpeta

| Carpeta | Qué tiene |
|---|---|
| `src/` | El juego, en Rust |
| `assets/` | Los shaders, la letra y la tabla de textos en inglés |
| `web/` | La versión para el navegador, ya compilada |
| `iphone/` | El proyecto de Xcode, con las bibliotecas ya compiladas |
| `descargas/` | Los ejecutables de Windows y Mac |
| `vendor/` | Copias modificadas de dos bibliotecas (ver [`vendor/LEEME.md`](vendor/LEEME.md)) |
| `capturas/` | Las imágenes de esta página |

## El juego que se construye solo

**El Corazón aprende de ti** (`src/mente.rs`). Mientras vuelas, una regresión lineal que se
ajusta en vivo (mínimos cuadrados recursivos con olvido) aprende dos cosas: dónde vas a estar
en 0,7 segundos y qué te cuesta más. Empieza de cero en cada partida y se nota:

- te habla de lo que descubre («el 71% de las veces esquivas hacia abajo») y actúa en consecuencia;
- dispara a donde vas a estar: verás tu propia silueta en rojo. Si cambias de idea, «¡LO ENGAÑASTE!»;
- «TE LEE n%» abajo a la izquierda es cuánto mejor predice que suponer que te quedas quieto;
- el director de oleadas elige lo que da justo la presión que toca, y aprieta si nadie te toca.

**El expediente** (`src/expediente.rs`). Lo que el Corazón sabe de ti son ocho páginas (cómo
esquivas, tu rincón, tu arma, lo que te pega, tu Pulso, tu definitiva, tus tarjetas y a dónde vas) y
cada una se llena con algo medido en esa partida. Se ven junto a «TE LEE», en la pausa y al elegir
ruta. Cuando cierra una página, algunas naves ya nacen sabiéndola. «TE LEE» es cuánto del expediente
tiene ya: llega a 100% al final del viaje, y con eso y los sellos rotos se abre el Corazón. Si se va
quedando atrás porque no te dejas leer, **aprieta**: las naves disparan más y llegan más seguido, los
escaneos van más rápido y la página más vacía se le va llenando sola, hasta que te alcanza.

- Las naves medianas y grandes vuelan con el **núcleo cerrado** mientras conserven más de la mitad
  de sus piezas. Lo que le pegues al núcleo se lo come el brazo que lo tapa.
- Ese rato lo usan para **estudiarte**: proyectan tu silueta donde creen que vas a estar y revisan si
  acertaron. Si terminan, se rearman contra ti y le mandan el dato al Corazón. Si las abres o las
  tumbas antes, el dato se pierde y te llevas un premio.
- Los jefes hechos de piezas se **rehacen** una vez, a medio núcleo, contra lo que más usas.
- El Corazón lee cada pelea con un jefe (la raya roja encima de su barra): mientras no termina, unos
  36 segundos, le sostiene lo último de la vida. Si va atrasado en leerte, el jefe aguanta hasta un
  60% más y el expediente se llena durante la pelea (`read_hold`, `tick_read` en `src/expediente.rs`).
- Todo jefe tiene un ritmo: por fuerte que vengas, la pelea alcanza a suceder. Una definitiva
  sola le quita completo hasta un tercio de la vida, pero solo si es tuya y ya le tumbó la coraza.
- Cuando la cámara se aleja, tus balas van más rápido y viven más: alcanzan igual y tardan lo mismo.
- Mientras un jefe **se presenta** (su entrada, su nombre y un momento más) tu nave no dispara y a
  él no le entra nada: empieza entero.

**Tanto casco** (`src/coraza.rs`). Con cascos de sobra y escudo, el Corazón contesta: balas doradas
y lanzas doradas que rompen el escudo y además pegan, ladrones que te arrancan un casco con una garra
(si los tumbas antes de que salgan, vuelve) y la cacería: cuando te rompen el escudo, van todos por ti
diez segundos, y si nadie te da, el escudo vuelve en el acto. Quien va con lo justo no ve nada de esto. Y para quien no se deja tocar,
la alerta: cinco ojos que se abren mientras nadie te da y se cierran con cada golpe. Con más ojos
abiertos hay más naves y más rápidas, y también más chispas y más puntos. El tope son seis cascos.

**El linaje** (`src/linaje.rs`). Tras cada jefe, las dos naves que más te costaron se cruzan: su
cría hereda ramas de las dos, muta y vuelve en el siguiente escenario.

**La forja** (`src/patron.rs`, `src/forja.rs`). Los ataques salen de una gramática que se llama a
sí misma (repetir, juntar, encadenar, reflejar) y hay balas semilla que se parten en otras. Con
eso se inventan jefes enteros y danzas de boyas. Los jefes conocidos llegan mutados o fundidos
de a dos. Ningún acontecimiento se repite en una partida hasta que salieron todos.

**Niveles dentro de niveles** (`src/dentro.rs`). El segundo escenario de cada vuelta termina con un
COLOSO: su núcleo muestra tu propia partida en vivo. Rómpelo, entra, y adentro hay otra nave
con otro nivel. Al fondo está la SEMILLA (tarjeta REGRESIÓN). La salida es un solo zoom.

**Escenarios inventados** (`src/mundo.rs`). Desde el sexto, una ruta lleva a un lugar con
terreno, colores, nombre, música y jefe generados, y con los eventos que más te cuestan.

**Lugares que se abren más adelante.** La supernova y el agujero negro nunca salen de primeros:
en las primeras rutas de cada vuelta se ve una carta con candado. La supernova se abre al vencer
cuatro escenarios y el agujero negro al vencer siete; desde ahí siguen en la mesa hasta que vayas.

- *Supernova* (`src/nova.rs`, `src/pulsar.rs`). Bajas por las capas de una estrella que se está
  muriendo, de hidrógeno a hierro, cada una más corta que la anterior. El hierro no arde: todo
  se cae al centro, rebota y revienta contigo adentro. Lo que queda pelea: un púlsar, una
  magnetar o dos estrellas de neutrones que terminan chocando.
- *Agujero negro* (`src/hoyo.rs`, `src/maw.rs`). La vista desde el espacio se calcula rayo por
  rayo: por eso el disco se dobla por encima de la sombra y un lado brilla más. Vuelas pegado al
  borde, donde el tiempo se frena y las balas casi se congelan, hasta que el horizonte te traga y
  el universo se queda del tamaño de una moneda. Adentro, acercarte al centro es ir al futuro y
  alejarte es volver al pasado: las balas regresan por donde vinieron. Afuera pasan miles o
  millones de años, y el linaje cría sin ti.

**Las trampas son de todos** (`src/trampas.rs`). Láseres, rocas, cometas, rayos, llamaradas,
plasma, prensas, soles, ondas de choque y agujeros también destrozan a los enemigos, pieza por
pieza. Cada baja así te paga y encadena un multiplicador. Tus balas empujan las rocas, y hay
tanques de combustible a la deriva que estallan con todo lo que tengan cerca. Las naves que caen
en trampas tienen crías que aprenden a esquivarlas.

**La cámara** (`src/camara.rs`). Cada escenario se ve primero desde el espacio y la cámara cae
hasta tu nave. En los miradores se aleja y descubres que volabas sobre los restos de un
gigante. Y uno de los dos primeros jefes de cada vuelta golpea la pantalla y acuesta el mundo:
por un rato vuelas hacia arriba.

**Realidades** (`src/grieta.rs`). En cada escenario se abre una grieta y el mundo de al lado se
mete por la derecha: una guerra entre dos flotas (`guerra.rs`), una noche de estrellas fugaces
donde se piden deseos (`deseos.rs`), un planeta donde el meteorito falló y hay dinosaurios y una
montaña que camina (`dinos.rs`, `volkan.rs`), un mundo donde el jefe final eres tú (`trono.rs`),
uno de tinta donde el tiempo solo camina si te mueves (`quieto.rs`), uno de luz donde tu estela
encierra lo que rodea (`luz.rs`) y una ciudad donde dos gigantes se pelean contigo en medio
(`duelo.rs`). Lo que pasa allá se queda allá: vuelves con el casco que traías.
Si caes del otro lado, cae tu otro tú, y regresas a tu realidad con un casco menos y sin premio.

**Duelo de titanes** (`src/duelo.rs`). La Hidra sale del mar frente a una ciudad de noche y la isla
que tienes detrás se levanta: es Volkán, y esta vez pelea de tu lado. Tú cortas cabezas y él las
quema. Si una lo muerde, haz que lo suelte; si se queda sin aguante, cae un rato y aguantas solo.
Cuando los dos chorros se encuentran, tu fuego a las cabezas empuja el choque. La vida de la Hidra
se calcula con lo que pegas de verdad, y el golpe que te iba a tirar lo para él, una sola vez. Sale
desde la segunda grieta.

**Las entradas** (`src/entrada.rs`). Primero se siente venir (tres segundos en los que algo cambia en
el lugar) y luego llega cada quien a su manera: adentro de un asteroide que revienta, por enfrente de
la cámara, detrás de una compuerta, de un salto por encima de ti, chocando con otro, armándose con la
chatarra que atrae o quebrando el cielo como un vidrio. El Corazón late tres veces en lo oscuro, cada
vez más cerca (`Game::heart_wakes`). Mientras entran no atacan ni se les puede pegar.

**La fluidez** (`src/gfx.rs`, `src/ritmo.rs`). Con la cámara lejos, el suelo se calcula a un píxel por
píxel del mundo y se copia; los efectos de pantalla solo se hacen cuando hay alguno, y lo que corre en
cada píxel real de la pantalla es lo mínimo. La copia de macroquad que va en `vendor/` manda los
vértices de una sola vez por tanda en lugar de una vez por llamada. Si aun así el aparato baja de 54
cuadros por segundo durante unos segundos, ahorra solo: el fondo se calcula un cuadro sí y uno no y
hay menos chispas a la vez. En la pausa se lee a cuántos cuadros por segundo va, si está ahorrando y
en qué lugar costó más.

**Lo que más te pega** (`src/flaqueza.rs`). Cada golpe queda anotado con su causa: láser, bala,
roca, choque, muro, rayo... Cuando el Corazón está seguro de qué te cuesta más, se ensaña con
eso. Si lo aguantas sin golpes un rato, lo dominas y te quedas con esa arma. En la pausa se ve
la cuenta.

**Habilidades definitivas** (`src/definitivas.rs`). Al vencer a un jefe te quedas con su poder: el
reflector del Prisma, las cabezas de la Hidra, el dragón, el aliento de Volkán, el bosque de
Gea, la supernova, el agujero negro, o uno de los tres que no son de nadie (tiempo congelado,
tus otras versiones y la nave colosal). Se cargan pegando, derribando y rozando balas. Al vencer
a otro jefe eliges: cambiar de poder o subir de nivel el que tienes.

**Nueve naves, y cada una se gana en su realidad** (`src/flota.rs`, `src/encuentro.rs`,
`src/hangar.rs`). Empiezas solo con la tuya. Cada una de las otras vive del otro lado de una grieta y
ahí es donde se gana, como la legendaria en el agujero negro: mientras dura la grieta está ahí, en lo
suyo, con lo que hay que hacer escrito debajo. Si la grieta se cierra antes, ahí sigue para la
próxima. Nada se guarda: la colección es de cada partida. Al ganar una se abre el hangar, y después
se abre cuando quieras (en la pausa o con la tecla V; desde otra nave, eso mismo te regresa a la
tuya). Las que no tienes se ven de lejos con la pista de dónde están. La definitiva TUS OTRAS
VERSIONES llama a pelear a las que ya ganaste. A las grandes es más fácil darles, y traen algo a
cambio; y cada una suelta su propio Pulso encima de la onda de siempre:

| Nave | Dónde y cómo se gana | Dispara | A favor | En contra | Su Pulso |
|---|---|---|---|---|---|
| La tuya | es tuya | tu cañón de siempre | el Pulso se carga 30% más rápido | ninguna sorpresa | la onda de siempre |
| Desvelada | 11:11: atrapa una estrella dorada y pide el cuarto deseo | estrellas que buscan solas | cada 33 roces se cumple un deseo | a los jefes les pega menos | llueven once estrellas |
| Veterana | 1914: vuela pegado a su ala | obuses que revientan | su plancha para una bala de frente y se repara sola | grande, y sus tiros van lentos | siete bombas al frente |
| Raptora | 65 000 000: derriba presas para ella | fuego de cerca que quema las balas | cada 120 piezas que muerde, +1 casco | grande, y no alcanza lejos | un rugido que deshace balas |
| Majestad | 404: gana siendo tú el jefe final | anillos de balas | las balas que rozas se ponen de tu lado | la más grande de todas | las balas cercanas cambian de bando |
| Grulla | A4: sigue los dobleces punteados hasta armarla | dardos que van y regresan | la más chica; el aire de las balas la aparta | pega menos, y el fuego le quita dos cascos | grullas que se llevan balas |
| Neón | 1982: enciérrala dos veces con tu estela | rayos que atraviesan y doblan en esquina | al moverte pintas un muro que para balas | quieta no tiene muro | una luz barre la pantalla |
| Minutera | 0: dale cuerda, tres vueltas a su alrededor | agujas que pegan dos veces | si te alcanzan, su reloj regresa 2 segundos (cada 80) | quieta dispara a la mitad | el tiempo camina contigo 5 segundos |
| **Eclipse** | agujero negro: quédate junto a ella hasta soltarla | doble hélice de luz robada | su Pulso abre un agujero negro que dura hasta que lo cierras | el Corazón cuenta los segundos | ese agujero negro |

La maniobra con la que llega cada una solo sale si llevas un rato sin cambiar: ir y venir no sirve
de escudo.

**La deuda de las naves** (`src/deuda.rs`). Cada nave de otra realidad es la única que cuida la
suya. Volar con la misma un escenario entero cuenta una ronda. Con una, nuestra realidad se rasga:
se abren fallas que se tragan las balas de todos y queman a quien las toca, enemigos incluidos. Con
dos, por ahí se cuelan naves de allá. A la tercera ya no hay ruta que elegir: su realidad te llama
y vas con ella a coser seis fallas, parándote encima de cada una. Si lo logras queda en paz y ya no
debe nada; si caes allá, o su mundo se deshace, esa realidad se apaga y la nave no vuelve en lo que
queda de la partida. Cambiar de nave entre escenarios baja la cuenta. La tuya, ECLIPSE y MINUTERA
no le deben nada a nadie (en la Realidad 0, sin ella, el tiempo no pasa).

**Un momento para mirar** (`src/mirada.rs`). Hay cosas que pasan demasiado rápido para verlas. Al
cruzar una grieta hay unos segundos de llegada: la cámara se aleja, el mundo va lento, nadie dispara
y abajo se escribe dónde estás. Y cuando aparece la nave que cayó al agujero negro, un acercamiento
de menos de siete segundos cuenta qué le pasó. **Gea** (`src/gea.rs`) tiene los suyos: entre una
estación y la siguiente sale el sol por detrás del planeta mientras cambia, y al final, cuando vuelve
la primavera, otro más largo. Cada estación es una pelea entera: tormentas en verano, el anillo que
se desgrana en otoño, cortinas de aurora y ventisca en invierno.

**La legendaria** (`src/eclipse.rs`). ECLIPSE es tu propia nave, la que cayó al agujero negro y sigue
congelada en el borde, detenida por hilos de luz. Para sacarla hay que quedarse a su lado hasta que se
revienten. Su Pulso abre un agujero negro que se traga balas, rocas y hasta la luz de los láseres; al
cerrarlo, todo sale de golpe. El Corazón, que es el dueño, suma cada segundo que lo usas, y antes de
pelear decide. Si pasaste de 90 segundos quiere ver si eres tan bueno sin poderes cósmicos: te la
arranca y es tu reverso quien la vuela, con su propio agujero negro (se lo cierras con tu Pulso). Si
supiste parar, te la deja.

**Cada jefe le teme a un poder** (`src/poderes.rs`). Los poderes que ganas se quedan y se cambian
(tecla C o el botón chico). Con el que le teme, al jefe se le cae la coraza; sin él se rehace y
cuesta mucho más. Con la coraza puesta, un definitivo al que no le teme apenas la raspa: limpia la
pantalla, pero no lo mata. Si no tienes el que hace falta pasa flotando un **eco**, un préstamo: sale
una vez por pelea (con los colosos y el Corazón, cada tanto), pega menos de la mitad y la coraza se
rehace en unos segundos. **La balanza** (`src/balanza.rs`): el Corazón pesa lo que más te salva y te lo
quita un rato.

**El Corazón invoca** (`src/invoca.rs`). A media pelea abre un ojo en el cielo y trae a los jefes
que venciste, corruptos y movidos por tres arterias: al cortarlas el jefe queda libre y te debe una
(embiste al Corazón o te presta su poder). También llama a los definitivos. Y pelea según lo que
traigas: con todas las tarjetas va más rápido, para que sea difícil con cualquier ventaja.

**El final** (`src/corazon.rs`, `src/reverso.rs`, `src/copia.rs`). El Corazón es siempre el último
jefe y es el único que te conoce:

1. Late tres veces a oscuras, cada vez más cerca, y te enseña tu expediente, las ocho páginas que fue llenando, y cuántas naves te estudiaron. Todo
   está medido en esa partida.
2. Su cuerpo se arma con los lugares que cruzaste y con las crías que más te costaron.
3. Abierto, tiene tres cámaras. Su vida se cuenta en segundos de tu propio fuego, así que ninguna
   ventaja lo vuelve un paseo. Si abusas de un arma le crece una coraza contra esa, que solo
   rompe tu Pulso. Entre cámara y cámara te mete en un recuerdo, con los colores al revés.
4. Baja un espejo. Tu reflejo te copia hasta que rompe el vidrio: es tu reverso, con tus mismas
   tarjetas, tu manera de volar, su propio Pulso y tu definitiva.
5. El último latido lo apagas tú. La vuelta termina saliendo por el punto blanco de tu nave.

**Todo se dibuja con cuentas** (`src/criaturas.rs`, `src/suelos.rs`, `assets/`). Los jefes, las
criaturas y los escenarios no son imágenes: cada uno es un programa para la tarjeta de video que
calcula músculos, placas, luz y tramado píxel por píxel. Por eso se mueven sin deformarse.

**El retrato** (`src/retrato.rs`). Al perder, tu partida se dibuja como un árbol: el tronco son tus
subidas y bajadas, cada tarjeta una rama, cada golpe una cicatriz.

## Cómo se juega

- **Moverte:** arrastra el dedo (o el ratón) en cualquier parte. La nave se mueve lo
  mismo que tu dedo, sin palanca. En teclado: WASD o flechas, Shift para precisión.
- **Disparar:** la nave dispara sola.
- **Recibir daño:** solo el punto blanco del centro de la nave cuenta.
- **El Pulso:** pasar rozando las balas enemigas lo carga y sube el multiplicador.
  Con la barra llena, un segundo dedo (o Espacio) suelta una onda que borra balas y
  daña todo a su paso. No hay bombas guardadas: el Pulso se gana jugando al filo.
- **La definitiva:** aparece al vencer al primer jefe. Se suelta tocando su icono, abajo a la
  derecha (tecla E en la computadora), cuando el círculo está completo.

## Ventajas

**Con tiempo, en el tablero.** Las cápsulas con icono duran unos segundos (la barra bajo cada
icono dice cuánto queda). Tomar otra igual suma tiempo. Las que tienen tres puntos van
cambiando: tómala cuando muestre la que quieres.

| | |
|---|---|
| Láser | rayo continuo que atraviesa todo |
| Abanico · Ráfaga · Misiles | más balas, más cadencia, misiles que persiguen |
| Tiempo lento · Fantasma | todo va lento menos tú · nada te toca, pero sigues rozando |
| Espejo · Relámpago | devuelve las balas · rayos a los más cercanos |
| Imán · Gemela | atraes el botín · una copia refleja tu vuelo |

**Fijas, con tarjetas.** Duran toda la partida. Eliges una al empezar, una por cada jefe y una
por cada élite. Con la del **Fénix** llevas alas de fuego y, si caes, renaces una vez: un ave
enorme cruza la pantalla y quema las balas. Hay comunes, raras, épicas y **fusiones**: si tienes las dos tarjetas correctas
aparece una carta dorada (por ejemplo Misiles + Metralla = Enjambre). La tarjeta que
abre una fusión lo dice abajo. Con chispas puedes cambiar las tres por otras, llevarte una más
o comprarle al mercader. Al terminar la partida todo vuelve a cero.

**Pactos.** Desde la segunda vuelta, o cuando ya no quedan tarjetas, aparecen tratos con el
Corazón: algo a tu favor y algo en contra. No se acaban. Los enemigos aguantan en proporción a
la fuerza de tu nave, así que un mazo completo no convierte la partida en un paseo.

## Enemigos modulares

Cada nave es un árbol de piezas armado por recursión (`src/naves.rs`): si rompes una pieza se
cae todo lo que colgaba de ella. Las clases nuevas usan piezas con trabajo propio:

- **Lancero** apunta con una línea y dispara un rayo. **Mortero** suelta orbes lentos en abanico.
- **Minador** siembra minas; si les disparas, dañan a los suyos.
- **Médico** repara y repone piezas de las naves cercanas.
- **Nido** fabrica drones. **Fortaleza** gira con escudos y placas.
- **Hidra**: al romper el núcleo, cada rama se vuelve una nave nueva.
- **Serpiente**: cadena larga con armas a los lados.
- **Élites**: con nombre y uno o dos rasgos al azar (blindado, veloz, volátil, inmortal, con
  escolta, voraz, fantasma). Guardan una tarjeta.

## La travesía

Eliges la ruta: al empezar y después de cada jefe se ofrecen hasta tres escenarios, cada uno
con un trato (más eventos y dos mejoras, jefe furioso que repara el casco, botín doble...).

**Los sellos** (`src/sellos.rs`). La primera vuelta pasa por los once lugares, en el orden que
quieras: la puerta del Corazón tiene un sello por cada jefe, y nadie llega al final sin haberlos
enfrentado a todos. En las vueltas que siguen son cuatro: los tres definitivos y el Prisma.

| Escenario | Terreno | Eventos | Jefe |
|---|---|---|---|
| Cinturón de Óxido | asteroides frente a un planeta con anillos | lluvia de rocas, mineros con láser, derrumbe, tren minero, cometas | La Excavadora: hay que arrancarle las placas para romper el taladro; luego embiste |
| Nebulosa Coral | cueva con medusas gigantes | tormenta eléctrica, medusas, esporas, cardumen, corales que crecen por recursión | La Medusa: tentáculos recursivos; cortar un tramo se lleva lo que cuelga |
| Estación Abandonada | un anillo roto sobre un planeta de noche | apagón, láseres de seguridad, compuertas, una nave que se ensambla en vivo, prensas | El Núcleo: tres anillos que giran protegen el ojo |
| Mar de Cristal | cristales bajo la aurora | cristales que rebotan balas, prismas que se parten, resonancia, tu reflejo, cortina de agujas | El Prisma: se parte, se vuelve a armar y suelta un reflector de lado a lado; hay que esconderse detrás de un muro |
| Corona Solar | la superficie de una estrella | llamarada (escóndete tras los escudos), viento solar, erupción, arcos de plasma, soles enanos | El Leviatán: si rompes un segmento del medio, la cola se vuelve otra serpiente |
| Océano de Talasa | mar abierto | marejadas, remolinos, peces voladores, tormenta y una ballena que ayuda si no le disparas | La Hidra |
| Neópolis | una ciudad de noche | hora pico, reflectores, fuegos artificiales, se busca | El dragón de faroles |
| Edén | un planeta vivo | géiseres, mariposas, plantas carnívoras, floración, el planeta respira | Gea: hay que entrar tres veces por la semilla |
| Supernova (se abre al vencer cuatro) | las capas de una estrella y después su explosión | capas que se queman, núcleos que se fusionan, el colapso, ondas con huecos | El Púlsar, la Magnetar o las Gemelas |
| Agujero negro (se abre al vencer siete) | disco de gas y después un embudo hecho de los demás lugares | ondas que se cierran, grumos, una nave congelada, el tiempo hacia atrás | La Singularidad: mientras más chica, más caliente. Que no coma |
| Corazón del Pulso | sus venas, por dentro | mezcla | El Corazón y tu reverso |

Los eventos de la tabla son los propios de cada lugar, pero también se cuelan los de otros, se
funden de a dos y se inventan. El jefe de la tabla siempre es el del lugar, cada vez con otra maña
(doble, enjambre, gigante, con escolta...). En dos escenarios de la primera vuelta, cuando cae,
llega un **segundo jefe**: el que de un golpe te acuesta el mundo y, más adelante, el que se arma con
lo que dejaste tirado.

Además pueden caer anomalías en cualquier escenario: un contrabandista que huye con
botín, un agujero negro, una emboscada, lluvia de oro, dos bandos que pelean entre sí, una nave
que pide ayuda, un mercader, un portal, un dado cósmico, tiempo roto y estrellas fugaces. No se
repiten hasta que salieron todas. Y un **némesis**: un as
enemigo con nombre propio que aparece por el tercer y el séptimo escenario, escapa cuando
pierde la mitad de sus piezas y vuelve más fuerte, hasta el duelo final.

Después del Corazón, la travesía vuelve a empezar una capa más afuera, más rápida y más dura, y
tres de los jefes de siempre vuelven **definitivos** (`src/ultimos.rs`, `src/sinfonia.rs`,
`src/rompecabezas.rs`, `src/tunel.rs`): la Medusa dirige una sinfonía de luz, el Núcleo te encierra
en un rompecabezas y la Excavadora te mete en su túnel.

## Sonido

No hay archivos de audio: `src/sonido.rs` genera los efectos y las canciones (una por
escenario, más portada, jefes, portal y el interior de los colosos). Las de los escenarios
inventados se componen con su semilla, y la melodía del Corazón sigue la forma de tu vuelo. Cada canción tiene una capa base y otra intensa que
sube cuando la partida se complica. La tecla M o el botón del altavoz cambian entre todo, solo
efectos y silencio.

## Idioma

El juego está escrito en español y sale en español si el aparato está en español. En cualquier
otro idioma sale en inglés. `src/idioma.rs` le pregunta al sistema (la lista de idiomas en iPhone y
Mac, el idioma de los menús en Windows, el del navegador en la web, `LANG` en Linux) y traduce cada
texto justo antes de dibujarlo con la tabla de `assets/en.txt`: español, una barra, inglés. `{}` es
un hueco. Los nombres inventados (jefes, lugares, danzas) también se arman en inglés. En la portada,
en la pausa y al final hay un botón ES | EN (tecla I). `PULSO_IDIOMA=en` lo fuerza al ejecutar. Una
prueba revisa que no quede ningún texto sin traducir.

## Efectos de pantalla

`src/efectos.rs` decide cuánto hay de cada uno y el shader de composición los dibuja: estelas,
remolinos, caleidoscopio, vidrio roto, glitch, ondas en negativo y piezas que salen volando.
Llegar a un lugar no distorsiona nada: la cámara solo se acerca. En la pausa (o con la tecla F)
los efectos se cambian a suaves, y entonces la cámara tampoco se mueve: los lugares se abren en
una ventana redonda.

## Entre dos

Cada quien vuela en su propio mundo y en su propia pantalla, pero uno depende del otro. Se entra
con el botón ENTRE DOS de la portada: por WiFi entre las apps de iPhone, Windows y Mac, con el mismo
enlace en la versión web, o con un compañero automático (CON UN ROBOT).

- **Fugas.** La nave que dejas escapar entra a la pantalla del otro, y más fuerte en cada cruce.
- **El Pulso es prestado.** El tuyo estalla en su mundo y el suyo en el tuyo.
- **Caída y rescate** (`src/cruces.rs`). Si caes, tu cápsula aparece en su mundo y tiene que quedarse
  junto a ella hasta sacarte. Mientras tanto ves su pantalla por la ventana de la cápsula y la
  puedes empujar. Si caen los dos, se acaba.
- **Seis retos que solo se superan entre dos**, dos por escenario y nunca los del anterior: PUERTAS
  (tu muro se abre a la altura del otro), A CIEGAS (tus láseres solo los ve él), CANDADOS (él tiene
  la llave de tu guardián), EL NÚCLEO VIAJERO (va de una pantalla a la otra), EL CAÑÓN (lo apunta el
  otro con su altura) y EL FARO (se apaga todo y su nave es tu única luz). Las grietas y el mirador
  también se cruzan juntos.
- **Las naves se ganan igual** (`src/encuentro.rs`). Los dos cruzan a la misma realidad, y ahí cada
  quien se gana la suya en su pantalla. La A4 se sigue abriendo mientras a alguno le falte doblar
  la GRULLA.
- **Jefes partidos** (`src/mitad.rs`). Una mitad para cada quien, y tienen que caer juntas: si una
  cae y la otra no, se levanta. Si la tuya está dormida porque él viene atrasado, tus balas le
  llegan a él.
- **El Corazón** los conoce a los dos. El reverso que te manda está hecho con las tarjetas y la
  manera de volar del otro, y el último latido solo se rompe si sueltan el Pulso a la vez.

Cómo está hecho:

- `src/red.rs`: el transporte. Un estado chico que se manda treinta veces por segundo, dieciocho en
  la web (el que llega tarde se tira), y recados numerados que se repiten hasta que el otro los
  confirma. Encima van dos líneas: UDP en la red local, que encuentra al otro saludando a los
  vecinos o con un código de cuatro letras, y la sala del enlace en la web.
- `src/juntos.rs`: qué se cuentan los dos y en qué paso va cada uno. **Cada aparato simula su propio
  mundo completo**; por la red solo viajan los cruces. Lo que empieza para los dos sale con la hora
  acordada: el que avisa espera lo que tarda el recado en llegar.
- `src/ensayo.rs`: el compañero automático es otra partida completa, sin dibujar, conectada por la
  misma línea con pérdidas y retraso fingidos. Sirve para jugar solo y para probar: con
  `PULSO_BOT=1 PULSO_DUO=ensayo` juegan dos pilotos entre sí, y con `PULSO_DUO=red` lo hacen dos
  copias de verdad.
- `PULSO_RETO=puertas,ciegas,candados` elige los retos, `PULSO_LUGAR=eden` el escenario e Insertar,
  Suprimir, F11 y F12 tumban al otro, a su mitad, a la tuya y a ti (con `PULSO_DEBUG=1`).

## Compilar

```sh
# navegador
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/pulso_travesia.wasm web/

# escritorio
cargo run --release

# iPhone (biblioteca para el proyecto de Xcode)
./compilar_ios.sh
```

En `vendor/` van dos bibliotecas con cambios: el motor (macroquad) y el sonido (quad-snd); qué se les
cambió está en `vendor/LEEME.md`. En Linux el juego corre sin sonido.

`PULSO_DEBUG=1` al compilar activa atajos de prueba: F5–F10 saltan a cada escenario, F1 al
jefe, F2 y E lanzan eventos, F4 anomalías, 1–8 formaciones, Shift+número ventajas, C suelta una
tarjeta, U prepara todas las fusiones, K da chispas, F3 llena el Pulso, F11 derrota al jefe, Z trae
un coloso, V abre su núcleo, J un jefe forjado (con Shift, el que gira el mundo), I una danza, X un
mirador, N un escenario inventado, Y salta al Corazón y G termina la vuelta.
La T deja lista la siguiente definitiva, Fin y AvPág prueban los trucos del último jefe y el
punto y coma recorre los planetas nuevos. Con `PULSO_BOT=1` al ejecutar, un piloto automático
(`src/bot.rs`) juega solo y escribe cómo le fue; así se midió la dificultad. Con `PULSO_ETERNO=1`
los golpes se cuentan, pero la nave no cae; con `PULSO_PRIMERA=eden` (o cualquier otro) ese es
siempre el primer escenario. `PULSO_GRIETA=6` hace que todas las grietas sean el duelo.

## Bibliotecas y letra

El juego usa [macroquad](https://github.com/not-fl3/macroquad), miniquad y quad-snd, de Fedor
Logachev, y [fontdue](https://github.com/mooman219/fontdue). `web/mq_js_bundle.js` viene de macroquad.
Dos de ellas van en `vendor/` con cambios, explicados en [`vendor/LEEME.md`](vendor/LEEME.md). La letra
es [Silkscreen](https://github.com/googlefonts/silkscreen), con licencia SIL OFL 1.1
(`assets/Silkscreen-OFL.txt`).
