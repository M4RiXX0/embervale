# Przewodnik gracza

[Powrót do README i tabeli sterowania](../README.md)

## Edytor postaci

W menu głównym wybierz **Edytuj postać**. Dostępne rasy to człowiek, elf,
mroczny elf, krasnolud, półelf, niziołek (półkrasnolud) i półmroczny elf. Wybierz płeć i kolory.
Z rozwijanych list wybierzesz fryzurę, kształt oczu, usta i detale twarzy, np. piegi,
bliznę lub okulary. Obok modelu 3D zobaczysz podgląd portretu. Obracaj model
przyciskami `<` i `>`. **Zapisz postać** ustawia wygląd we
wszystkich światach (`character.ron` w katalogu danych). Esc lub **Anuluj**
porzuca zmiany. Rasa zmienia wygląd, wysokość oczu i postaci oraz limity HP/MP.
Stare profile wilkoczłeka, orka i smoczego ludu (także gnoma) są odczytywane odpowiednio jako
półelf, niziołek (półkrasnolud) i półmroczny elf z zachowaniem wyboru kolorów.
W ekwipunku model pokazuje założoną zbroję. Ręce postaci mają prosty, kanciasty
kształt bez osobnych palców. W widoku pierwszoosobowym przedmiot jest przypięty do prawej dłoni postaci.
Oba ramiona obracają się w barkach. Lewa ręka lekko kołysze się w spoczynku,
a w marszu porusza się przeciwnie do lewej nogi. Przy cofaniu kierunek wymachu
się odwraca. Kiedy idziesz w bok, nogi rozstawiają się i zbliżają do siebie.
W przysiadzie postać ugina kolana i stawia krótsze kroki. Spójrz w dół, żeby zobaczyć tułów,
nogi i założone ubrania. Bloki są trzymane z boku, narzędzia mają grubość nadaną
według obrysu ikony, a inne przedmioty pokazują tę samą grafikę co w plecaku.

Chód ma prędkość 4,5 kratki/s. Po przytrzymaniu **Ctrl** postać rozpędza się
do 7 kratek/s w 0,18 s. Rytm rąk, nóg i kołysania kamery wynika z przebytej
drogi. Przy lądowaniu kolana lekko się uginają. **Ustawienia → Grafika → Ekran → Ruch
kamery** pozwala zmniejszyć kołysanie i odrzut po trafieniu lub je wyłączyć.

## Światy i tryby

**Graj** otwiera **Moje światy**. Przy zapisie kliknij **Graj**, żeby do niego wrócić.
Przycisk **Nowy świat** otwiera formularz. Nazwa może mieć do 24 znaków,
w tym polskie litery, cyfry i spacje. Enter tworzy świat przy aktywnym polu nazwy.
Puste pole nadaje nazwę „Nowy świat” lub „New World” zgodnie z językiem gry.
Jeśli nazwa jest zajęta, gra wybiera pierwszy wolny numer, np. „Las (1)”, „Las (2)”.

Przy pierwszym wejściu do gry krótki komunikat pokazuje sterowanie ruchem, skokiem
i sprintem. Uwzględnia Twoje przypisania. Gra pamięta to lokalnie w pliku
`welcome-seen`, również kiedy dołączasz do innego świata przez LAN.

Lista pokazuje zapisy od najnowszego, po pięć na stronę. **Zmień nazwę** zmienia tytuł.
**Usuń** po potwierdzeniu przenosi zapis do kosza. Z kosza można go przywrócić lub
po kolejnym potwierdzeniu usunąć trwale. Kopie `.bak` pozostają na dysku.

### Multiplayer w sieci lokalnej

1. Gospodarz wybiera **Graj → Nowy świat** i włącza **Udostępniaj w LAN**.
   W istniejącym świecie ten sam przełącznik znajdziesz po naciśnięciu Esc.
2. Na innych komputerach uruchom tę samą wersję gry z tymi samymi danymi.
   Wybierz **Multiplayer · LAN**. Lista odświeża się automatycznie.
3. Kliknij nazwę świata z adresem gospodarza. Do jednej gry może dołączyć
   siedmioro gości. Gość wychodzi przez **Esc → Rozłącz**.

Gra solo uruchamia serwer w procesie gry. Prywatny świat nie otwiera portów.
Każdy świat pamięta swoją opcję LAN, również po ponownym wczytaniu. Wyłączenie
udostępniania rozłącza gości i blokuje kolejne połączenia. Wpis na liście
znika po około czterech sekundach. Wyjście gospodarza kończy sesję.

Po dołączeniu gościa otwarcie menu przez Esc nie zatrzymuje świata. Na
[serwerze dedykowanym](lan.md#serwer-dedykowany) czas płynie nawet bez graczy.
Licznik uwzględnia tylko połączone osoby. Wszyscy grają
w tym samym trybie i dzielą teren, zwierzęta, uprawy, łupy, skrzynie, ogniska i paleniska.
Każda postać ma własny ekwipunek, rozwój, zdrowie, odkrytą mapę i pozycję.
Świat wraz z postępem gości zapisuje gospodarz. Zachowaj plik `lan-id` ze
swojego katalogu danych, aby przy ponownym dołączeniu wrócić do tej samej postaci.
Dwa komputery z kopią tego samego identyfikatora nie dołączą jednocześnie.

Udostępniaj świat tylko w zaufanej sieci. Każdy, kto ma dostęp do otwartego
świata, może dołączyć i budować. Gra nie ma uwierzytelniania ani szyfrowania.
Wykrywanie wymaga rozgłoszeń IPv4 w tej samej sieci. Gra korzysta z jednego
z portów 42740–42743 dla UDP i TCP. Jeśli lista jest pusta, sprawdź opcję LAN
u gospodarza, izolację urządzeń Wi-Fi i reguły zapory dla sieci prywatnej.
Gra przyjmuje adresy prywatne IPv4, link-local i pętli zwrotnej.
Nie przekierowuj portów w routerze.

### Sterowanie i mapa

W menu **Sterowanie** kliknij skrót, naciśnij nowy klawisz i wybierz **Zastosuj**.
Zajęte klawisze zamieniają się miejscami. Esc anuluje przypisywanie. Zmiany trafiają do `controls.ron`.
Minimapa pokazuje teren z północą u góry i kierunek patrzenia gracza.
**M** otwiera mapę okolicy (320 × 320 bloków). M lub Esc zamyka mapę.
**LPM** na dużej mapie stawia błękitną flagę celu, **PPM** ją usuwa.
Złoty domek wskazuje miejsce odrodzenia. Czerwona czaszka oznacza miejsce
ostatniej śmierci. Znika, gdy do niego wrócisz na podobnej wysokości.
Pod dużą mapą znajdziesz odległości w poziomie oraz wysokość paleniska
i miejsca śmierci. Jeśli znacznik wychodzi poza mapę, szukaj go na krawędzi.
W świecie z połączonymi brzegami kierunek prowadzi najkrótszą drogą.
**F1** ukrywa lub przywraca HUD oraz model gracza. Oba skróty można zmienić w ustawieniach.
Mysz, Esc, cyfry 1–9 i skrót M w pauzie pozostają stałe. Jeżeli starsza konfiguracja
używa 8 lub 9 do innej akcji, zachowuje ona pierwszeństwo do zmiany przypisania.

### Zapisywanie gry

Każdy świat ma własne losowe ziarno, teren, stan gracza, tryb, ekwipunek i słońce.
U gospodarza **Esc**, potem **M** zapisuje i wraca do wyboru. F6 zapisuje ręcznie przy domyślnych skrótach.
Gra zapisuje również przy tworzeniu, co 30 s gry, przy Esc i na żądanie zamknięcia okna.
Nie zamykaj procesu siłą. Gra przechowuje światy w katalogu `saves-v1.0`.
Nowe pliki mają format `world-N-HEX.ron`, gdzie HEX to bajty UTF-8 nazwy zapisane
szesnastkowo. Nie zmieniaj nazw ręcznie. Kosz używa rozszerzenia `.trash`.
Nie uruchamiaj kilku instancji na tych samych zapisach.

### Biomy, woda i jaskinie

Gra obsługuje wyłącznie format **1.0**. Światy z wcześniejszych testów pozostają
w osobnym katalogu. Nazwę biomu zobaczysz pod minimapą i na mapie **M**.
Na dużych mapach kontynenty mają po kilka tysięcy bloków szerokości.
Między nimi rozciągają się oceany o głębokości ponad 100 bloków.
W głębi lądu nawet głębokie zagłębienia z wodą są jeziorami.

- Na polanie dominują trawy. Wśród kęp rosną maki, chabry i stokrotki.
  Wypatruj malin i jagód przede wszystkim w lasach. Zbierzesz wysokie kępy
  trawy, a niskie źdźbła pozostają dekoracją. Można na nich stawiać bloki.
  Las mieszany oraz bór świerkowy mają gęstsze korony, paprocie, borowiki i jagody.
  W gęstych partiach lasu szukaj grzybów, pod świerkami kęp jagód,
  a w podszycie brzeziny paproci i malin.
- Miejsce startu ma suche, równe podłoże. Pod dom szukaj szerokich
  polan w dolinach. W górach łagodne podnóża przechodzą w żleby i granie.
  Najwyższe szczyty na dużych mapach sięgają około **Y = 400–450**.
  Nad granicą lasu leżą hale, a na grzbietach śnieg przeplata się z odkrytą skałą.
  Na halach wypatruj szarotek i wrzosu. Wrzos rośnie też na prześwitach w borze.
  Małe światy mogą nie pomieścić wszystkich siedlisk.
- Na zboczach występują wychodnie wapienia, łupku, granitu i bazaltu.
  Te skały można wydobyć kilofem i wykorzystać do budowania. Warsztat
  przyjmuje je także razem jako kamień do cegieł i części narzędzi. Piaskowiec
  pozostaje oddzielnym materiałem. Żelaza szukaj w zwykłym kamieniu od Y = −5 w dół.
- Za polaną wypatruj skalnych wejść w zboczach. Opadające korytarze łączą się
  z bocznymi tunelami i komorami. Część odnóg urywa się pod dnem zbiorników.
  W głębi robi się ciemno, więc przyda się zaklęcie **Świetlik**.
  Najniższe jaskinie mają przejścia na **Y = −255**. Pod stopami zobaczysz
  ciemną, spękaną **skałę macierzystą** na **Y = −256**. Nie da się jej wydobyć
  ani zastąpić innym blokiem, również w trybie kreatywnym.
- Na północ od punktu startu znajduje się jezioro, a w małym świecie staw.
  Wzdłuż piaszczystych brzegów rosną trzciny. Pod piaskiem można wydobyć
  piaskowiec. W warsztacie z 4 bloków piasku zrobisz 4 bloki piaskowca.
- Tafla jezior i oceanu leży na **Y = 0**. Jasny turkus na mapie oznacza
  płyciznę, a granat głębinę. Płyń klawiszami ruchu, przytrzymaj **Spację**,
  aby wypłynąć lub wyjść na brzeg, albo **lewy Shift**, aby zanurkować.
  Po puszczeniu klawiszy postać wypływa. Blok wypiera wodę w zajętej komórce.
  Woda pozostaje w naturalnych zbiornikach i nie rozlewa się do wykopów obok.
  Na piaszczystym dnie rosną rośliny wodne. Po zebraniu możesz je umieścić
  na stałym podłożu pod wodą. W jeziorach spotkasz wychodnie wapienia,
  a w oceanie odsłonięty bazalt.
- W przetrwaniu przytrzymaj **PPM** na dojrzałym krzewie przez 0,8 s bez narzędzia
  w dłoni. Zbierzesz trzy owoce. Kolejny zbiór
  jest możliwy wiosną po 75 sekundach, latem po 62,5 s, jesienią po ok. 83 s, zimą po 125 s. Zapis przechowuje pozostały czas.
  Wybierz owoce na pasku i naciśnij **PPM** z dala od krzewu i skrzyni.
  Maliny dają 16 punktów sytości i 6 wody, a jagody 10 sytości i 12 wody.
  Cały krzew wytniesz sztyletem, przytrzymując **LPM**. Pozostałe rośliny
  zbieraj bez narzędzia. Puszczenie przycisku lub zmiana celu przerywa zbiór.

### Głód i pragnienie

W przetrwaniu w lewym dolnym rogu są trzy kręgi. Pierwsze dwa wskazują
**sytość** i **wodę**, a trzeci wybrane zaklęcie. Długość kolorowego łuku
i liczba pod ikoną pokazują zapas do 100 punktów. Gdy stoisz bezczynnie z pełnym zdrowiem i maną,
sytość wystarcza na 30 minut gry, a woda na 20 minut. Sprint, szybkie pływanie
i regeneracja zdrowia oraz many przyspieszają zużycie obu zapasów.

- **PPM** z owocami lub posiłkiem w dłoni uzupełnia zapasy. Zdrowie i energia odnawiają się
  stopniowo. Gdy oba zapasy są pełne, owoce zostają w plecaku.
- Aby się napić, spójrz na wodę z odległości do 4,5 bloku i wciśnij **G**.
  Jeden łyk dodaje 45 punktów wody. Możesz pić też podczas pływania.
  Skrót zmienisz w menu **Sterowanie**.
- Przy obu zapasach na poziomie co najmniej 40% odzyskujesz 1 HP co 8 sekund.
  Koszt każdego odzyskanego punktu to 1,5 sytości i 1 wody.
- Gdy którykolwiek zapas spadnie poniżej 20%, krąg zmieni kolor na czerwony,
  a energia zacznie wracać o połowę wolniej. Pusty krąg blokuje
  sprint i odbiera 1 HP co 10 sekund, aż zostanie 1 HP.

Po odrodzeniu oba zapasy są pełne. Pauza zatrzymuje zużycie. W trybie kreatywnym
głód i pragnienie są wyłączone.

### Obserwacja zwierząt i polowanie

Wyceluj w zwierzę z odległości do 18 bloków, żeby zobaczyć jego nazwę i zdrowie.
Przytrzymaj **lewy Shift** i podchodź od tyłu. Spokojne zwierzęta lądowe
wykrywają wtedy ruch dopiero z około ćwierci do jednej trzeciej zwykłej
odległości. Gdy zwierzę patrzy na ciebie, zachowuje pełny zasięg wykrywania.
Kucanie tuż obok zwierzęcia lub po spłoszeniu stada nie zapewnia ukrycia.
Zasłoń się pniem lub ścianą, żeby przerwać kontakt wzrokowy.
Zbliż się na 3,5 bloku i przytrzymaj **LPM**. Możesz uderzyć pięścią albo
wybrać na pasku miecz lub sztylet. Utrzymaj celownik na zwierzęciu do momentu
trafienia. W przetrwaniu możesz też wybrać **Iskrę** i rzucić ją klawiszem **R**.
Celuj w tułów lub głowę. Kamień i inne stałe przeszkody zatrzymują atak.

**Dzik** może sam zaatakować, gdy podejdziesz do niego na odległość 4,5 bloku.
**Kozica** i **dzik** mogą
odpowiedzieć szarżą na pierwszy cios, jeśli go przeżyją. Reszta grupy ucieka.

**Wilk** i **niedźwiedź** tropią gracza do ostatniego miejsca, w którym go
widziały. Potrafią obejść przeszkodę i pokonać stopień wysokości jednego bloku.
W LAN wybierają najbliższego widocznego gracza i to on otrzymuje ostrzeżenie.
Udany atak wilka zabiera 3 HP, a niedźwiedzia 5 HP przed redukcją pancerza.

Podczas szarży dzik lub kozica kończy krok, obraca się w twoją stronę i przez około pół sekundy
opuszcza głowę. Potem biegnie prosto. Zrób unik w bok, schowaj się za przeszkodą
lub rzuć **Osłonę**. Szarża trwa do 1,5 s i może zadać jeden cios o sile 2 HP.
Po ataku zwierzę ucieka. W trybie kreatywnym każde zwierzę
pada po jednym trafieniu i nie daje XP.

| Zwierzę | HP | XP | Gdzie go szukać | Łup |
|---|---:|---:|---|---|
| Lis | 7 | 3 | Las mieszany, brzezina, bór świerkowy i polana. Ściga zające i bażanty. | 1 mięso lisa, 1 futro lisa, 1 kość |
| Wilk | 15 | 14 | Lasy, bory, brzeziny i hale | 3 mięsa wilka, 1 futro wilka, 2 kości |
| Niedźwiedź | 28 | 26 | Lasy, bory i brzeziny | 7 mięs niedźwiedzia, 3 skóry niedźwiedzia, 4 kości |
| Dzik | 10 | 8 | Las mieszany, brzezina i mokradła. Bywa w małych grupach. | 4 mięsa dzika, 2 skóry dzika, 2 kości, 2 kły |
| Zając | 5 | 2 | Polana, brzezina, bór świerkowy i hale. Ucieka przed lisem. | 1 mięso zająca, 1 futerko zająca, 1 kość |
| Kozica | 9 | 5 | Hale i skalne lub zaśnieżone półki w górach. | 2 mięsa kozicy, 1 skóra kozicy, 2 kości, 2 rogi |
| Jeleń | 8 | 4 | Polana, brzezina, las mieszany i bór świerkowy. Jest szczególnie płochliwy. | 3 porcje jeleniny, 2 skóry jelenia, 2 kości, 2 sztuki poroża |
| Bażant | 6 | 2 | Polana i brzezina. Dziobie ziemię, a podczas ucieczki podskakuje i trzepocze skrzydłami. | 1 mięso bażanta, 3 pióra, 1 kość |
| Okoń | 6 | 1 | Ławice w jeziorach o głębokości co najmniej dwóch bloków. | 1 surowy okoń, 2 łuski |
| Śledź | 5 | 1 | Ocean, pod powierzchnią wody, także nad głębokim dnem. | 1 surowy śledź, 1 łuska |

Podejdź do łupów, żeby je zebrać. W wodzie zdobycze wypływają na powierzchnię.
Jeśli plecak jest pełny, zostaną w świecie. Gdy zabraknie miejsca na kolejne
stosy na ziemi, zbierz część przedmiotów przed zadaniem ostatniego ciosu.
Mięso, skóry, futra i ryby różnych gatunków tworzą osobne stosy. Surowego mięsa i ryb
nie można jeszcze zjeść. Po wczytaniu świata
populacja odtwarza się na nowo, a niezebrane łupy pozostają w zapisie.

W **uroczysku** rozpoznasz chłodny odcień trawy, brzozy ze świerkami i skupiska
chabrów i grzybów. Tylko tam latają świetliki. Zaklęcie **Świetlik**
działa we wszystkich biomach. Uroczyska pojawiają się w światach z pasmami górskimi.

### Grafika, ładowanie i pauza

**F11** przełącza między oknem a pełnym ekranem na bieżącym monitorze.
Działa też **Alt + Enter**. Po powrocie do okna gra przywraca jego rozmiar.

W **Ustawieniach** wybierzesz język i przejdziesz do sterowania lub grafiki.
Na rozwiniętej liście kliknij opcję albo użyj strzałek w górę i w dół oraz Enter.
Esc i kliknięcie poza listą zamykają ją bez zmiany wyboru. Wartości liczbowe
zmienisz suwakiem lub przyciskami − i +. **Grafika** ma pięć zakładek.

- **Ekran** pozwala zmienić tryb, rozmiar okna, pionowe pole widzenia
  (40–100°), synchronizację pionową i limit FPS. Domyślnie limit jest wyłączony.
- **Świat** ustawia zasięg widoku od 2 do 32 chunków, jakość obrazu,
  wygładzanie krawędzi, styl kolorów, mgłę i poświatę. **Automatyczny balans
  CPU i GPU** dostosowuje obciążenie do czasu klatek. Nowa instalacja
  startuje z zasięgiem 16 chunków. Jeśli masz już zapisane 8, wybierz tu 16
  lub użyj **Domyślne**.
- **Cienie** pozwalają wybrać zasięg względem widoku, rozdzielczość mapy,
  filtr i cienie chmur. Przy 16 chunkach i 100% cienie sięgają 256 bloków.
- **Niebo** reguluje jakość, pokrycie, wysokość i prędkość chmur.
  Domyślnie zaczynają się na Y = 120. W locie lub na górskim szlaku
  możesz wejść w chmurę i wyjść ponad jej wierzchołek.
- **Natura** reguluje zasięg roślin i ich kołysanie. Niską trawę i cienie
  roślin możesz wyłączyć osobno. Domyślnie rośliny widać do granicy terenu.

**Zastosuj** zapisuje wybór dla wszystkich światów w pliku `graphics.ron`.
**Anuluj** i Esc odrzucają zmiany. Przywrócenie domyślnych też wymaga
zatwierdzenia. Skrót F11 działa od razu. Szczegóły opisują
[ustawienia grafiki](graphics.md).

Pasek podczas wejścia do gry pokazuje liczbę przygotowanych siatek chunków
w początkowym obszarze widoku, bez ponownego liczenia kopii w pętli.
W czasie gry **Esc** otwiera pauzę. Gdy grasz samodzielnie na lokalnym
serwerze, świat zatrzymuje się także w ustawieniach otwartych z pauzy.
Dotyczy to również świata udostępnionego bez gości. Jeśli ktoś dołączy,
symulacja ruszy nawet przy otwartej pauzie. Gdy ostatni gość wyjdzie,
świat ponownie się zatrzyma, o ile wciąż masz otwartą pauzę.

**Plecak, mapa, skrzynia, warsztat i przełączenie okna nie zatrzymują czasu.**
Nadal możesz spaść, zgłodnieć lub odnieść obrażenia. Esc w plecaku lub na
mapie zamyka ten widok. Naciśnij ponownie Esc w grze, żeby otworzyć pauzę.

### Rozmiar i granice nowego świata

Wybierz **Graj → Nowy świat**, tryb, rodzaj granicy i jednostkę (1 chunk = 16 kratek na osi).
Przejście na chunki zaokrągla promień w górę. Kliknij liczbę i wpisz 16–65 536
kratek lub 1–4096 chunków. Enter zatwierdza, Backspace usuwa cyfrę, Esc anuluje.
Możesz też użyć przycisków − i +. Kliknij **Stwórz świat**.
Domyślny promień to 65 536 kratek (4096 chunków) z pętlą. Pełny świat ma 131 072 × 131 072 kratek, czyli 8192 × 8192 chunków. Gra ładuje tylko okolicę gracza. Rozmiar jest stały po utworzeniu.

- Promień 10 000 (625 chunków) daje kwadrat 20 000 × 20 000. Na osiach X i Z
  kratki mają numery od −10 000 do 9999. Granice leżą na −10 000 i +10 000.
- **Bariera** zatrzymuje gracza także w locie. **Pętla** łączy przeciwległe
  krawędzie na obu osiach. Teren po drugiej stronie widać przed przejściem;
  można przez granicę budować i kopać. Przejście nie wyświetla komunikatu.
  Pozycja jest widoczna tylko w diagnostyce F3. Ostrzeżenie dotyczy wyłącznie bariery.

Świat ma 769 warstw od Y=−256 (niezniszczalne dno) do Y=512 włącznie.

### Zapis i odzyskiwanie świata

- Gra obsługuje wyłącznie format 1.0. Zapis zawiera zmiany względem terenu i lasu generowanych z ziarna.
- Co 30 sekund aktywnej gry powstaje migawka świata. Serializacja, kopie i zapis
  działają w tle. Zapis ręczny i wyjście czekają na wcześniejszy autozapis, a potem
  zapisują najnowszy stan. Duże światy nadal wymagają czasu na utworzenie migawki.
- Obok pliku świata gra zachowuje do trzech poprzednich stanów: `*.prev1.bak`
  (najnowszy), `*.prev2.bak`, `*.prev3.bak`.
  **Odzyskiwanie:** zamknij grę, skopiuj bieżący plik `.ron` w bezpieczne miejsce,
  a potem skopiuj wybraną kopię pod dokładną nazwę oryginalnego `.ron`.
  Kopie pozostają pod dawną nazwą po zmianie nazwy lub usunięciu świata.
- Przy zamykaniu okna w świecie gra czeka na udany zapis. W przypadku błędu
  sprawdź wolne miejsce i uprawnienia katalogu zapisów, a potem ponów zapis.
  Wymuszone zakończenie procesu nie daje takiej ochrony.
- Limit pojedynczego zapisu wynosi 64 MiB, a konfiguracji lub katalogu języka 1 MiB.
  Gra oczekuje zwykłych plików, nie dowiązań symbolicznych. Nieudana podmiana
  pliku nie usuwa ostatniego zapisu. Pliki PNG terenu mają limit 4 MiB na kafelek.

### Tryby gry

- **Kreatywny**: bez limitów materiałów i obrażeń. F przełącza lot,
  Spacja wznosi, Shift obniża. Lot: 16 kratek/s, z Ctrl 40 kratek/s
  (także w pionie). Kolizje nadal działają.
- **Przetrwanie**: zacznij z pustym plecakiem. Przytrzymaj LPM na bloku,
  aż pasek pokaże zakończenie kopania. Zebrany blok trafia na odpowiednią pozycję.
  Po zebraniu znaleziska kopanie jest wstrzymane na 0,35 s, także przy trzymaniu LPM.
  PPM zużywa jeden blok. C zamienia 1 drewno w 4 deski, V zamienia 4 kamienie
  w 4 kamienne cegły. Wysoki upadek zadaje obrażenia.

### Obrażenia i odrodzenie

Po trafieniu krawędzie ekranu czerwienieją, a liczba przy celowniku pokazuje
faktyczną utratę HP po uwzględnieniu pancerza. Gdy zostaje najwyżej jedna
czwarta zdrowia, krawędzie delikatnie pulsują.

Po śmierci zobaczysz jej przyczynę i współrzędne miejsca, w którym zginęła
postać. Wybierz **Odrodź się** lub naciśnij **Enter**. Wrócisz przy wybranym
palenisku, a gdy nie ma tam miejsca, na środku świata. Zachowujesz ekwipunek
i doświadczenie. Świetlny krąg oznacza powrót. Przez 1,65 s zwierzęta nie mogą
cię zranić. Możesz też wyjść do menu. Przy kolejnym wejściu zaczniesz
w miejscu odrodzenia.

## Rozwój w przetrwaniu — E → Rozwój

Do poziomu 2 potrzebujesz 100 XP. Każdy kolejny awans kosztuje o 25 XP więcej.
Na poziomie 2 zbierasz 125 XP, na poziomie 3 kolejne 150 XP. Nadwyżka
przechodzi na kolejny poziom. W zakładce **Rozwój** pasek pokazuje postęp
od ostatniego awansu. Pierwsze 60 awansów daje po 2 punkty.
Kliknięcie wiersza z plusem wydaje punkt
na stałe (maks. 20 na atrybut). Siła zwiększa obrażenia wręcz o 1, Zręczność tempo
ataków o 2%, Witalność daje 3 HP, Wytrwałość 0,5 energii, Intelekt 3 MP
i 1 leczenia za każde 2 punkty, a Magia (dawniej Duch) 10% bazowej regeneracji many.

Od poziomu 3 można swobodnie zmieniać jeden aktywny talent: Biegacz zmniejsza koszt
sprintu z 1 do 0,7 pkt/s, Uzdrowiciel dodaje 3 do leczenia, Szermierz 1 do obrażeń wręcz.
Żółty pasek pod maną pokazuje energię. Po jej wyczerpaniu
regeneracja zatrzymuje się na 3 s. Bazowo masz 10 pkt. Energia wraca w tempie 1,2 pkt/s, przy
kucaniu 1,32 (×1,1), siedzeniu **X** 1,5 (×1,25), leżeniu **Z** 1,8 (×1,5).
Ponowny nacisk, ruch lub skok kończy odpoczynek, jeśli można wstać. Trzeba
odzyskać 2 punkty przed kolejnym sprintem. Tryb kreatywny nie ma tego limitu.

Co 5 wykonanych narzędzi, dojrzałych zbiorów lub pokonanych zwierząt rośnie ranga
odpowiedniej umiejętności (maks. 10). Każda ranga Rzemiosła zwiększa tempo pracy
pasującym narzędziem o 2,5%, Uprawy przyspiesza wzrost o 3%, a Walki atak o 1%.
Nagrody XP za zbiory i wytwarzanie maleją wraz z odpowiednią rangą.

## Magia w przetrwaniu — koło zaklęć

Przytrzymaj środkowy przycisk myszy, przesuń wskaźnik na sektor i puść przycisk.
Środek i zablokowane sektory pozostawiają poprzedni wybór. **R** rzuca czar.
Koło otwiera się nad kręgami sytości i wody. Jasna kropka pokazuje kierunek
wyboru. W środku sprawdzisz koszt i czas odnowienia lub wymagania czaru.
Medalion pokazuje koszt w MP, a po użyciu łuk i pozostały czas. Iskra odnawia
się po 0,6 s, Świetlik po 1 s, Osłona po 4 s i Leczenie po 5 s. Każdy czar
ma osobne odliczanie. Nieudana próba nie zużywa many.

| Zaklęcie | Intelekt | Magia | Koszt | Działanie |
|---|---:|---:|---:|---|
| Iskra | 2 | 1 | 3 MP | Pocisk leci do 15 bloków, zadaje 6 obrażeń + 1 za każde 2 punkty Intelektu. Zatrzymuje się na stałych blokach. |
| Świetlik | 1 | 1 | 2 MP | Rozjaśnia powierzchnie terenu do 8 bloków od gracza przez 45 s. Nie rzuca cieni. |
| Osłona | 1 | 2 | 4 MP | Blokuje jedną szarżę dzika lub kozicy w ciągu 12 s. Nie chroni przed upadkiem. |
| Leczenie | 2 | 2 | 5 MP | Przywraca do 5 HP plus premie Intelektu i Uzdrowiciela. |

Nowa postać zaczyna bez czarów. Po pierwszym awansie możesz wydać po jednym
punkcie na Intelekt i Magię, aby odblokować Świetlik. Pierwsze odblokowane
zaklęcie pojawi się w medalionie. Świat zapamiętuje wybór czaru.
Po prawej stronie HUD-u ikony Świetlika i Osłony pokazują pozostały czas działania.
Trwające efekty wygasają po wyjściu ze świata.

## Życie, mana i doświadczenie

| Rasa | Start HP / MP | Przyrost HP / MP na poziom |
| --- | --- | --- |
| Człowiek | 20 / 10 | +2 / +2 |
| Elf | 18 / 18 | +2 / +3 |
| Mroczny elf | 16 / 22 | +2 / +4 |
| Krasnolud | 28 / 6 | +3 / +1 |
| Półelf | 20 / 14 | +2 / +3 |
| Niziołek | 22 / 8 | +3 / +1 |
| Półmroczny elf | 18 / 16 | +2 / +3 |

Awans dodaje przyrost do obecnych wartości, nie leczy do pełna. Limit każdej
puli wynosi 9999. Odrodzenie odnawia obie pule. Zmiana rasy
przelicza zasoby proporcjonalnie (HP w dół, minimum 1 dla żywej postaci).

W przetrwaniu w lewym górnym rogu widać portret, poziom oraz paski życia (HP), many (MP) i energii.
Mana odnawia się bazowo w tempie 1 MP co 3 sekundy aktywnej gry.
**F3** pokazuje podpowiedzi i diagnostykę.

Zbieranie surowców,
kopanie i ścinanie drzew nie dają XP. Doświadczenie zdobywasz wyłącznie w przetrwaniu:

- **Warsztat**: złożenie prostego narzędzia +2–10 XP, kamiennego +3–20 XP. Same części nie dają XP.
- **Uprawa**: wybierz kępę trawy na pasku i kliknij PPM na wierzchu wolnej ziemi lub darni.
  Bez premii za rangę złote kłosy dojrzewają wiosną w 45 sekund, latem w 37,5,
  jesienią w 50, a zimą w 75 sekund. Zbierz je LPM (+1–6 XP, 3 kępy).
  Wcześniejszy zbiór zwraca jedną sadzonkę bez XP. Zniszczenie podłoża niszczy uprawę.
  Możesz mieć do 256 upraw. Wzrost zatrzymuje się w menu, a zapis pamięta wiek roślin.
- **Walka** daje 1–8 XP za pokonanie zwierzęcia, również za pomocą Iskry.
  Nagroda zależy od gatunku. Celuj i przytrzymaj LPM w odległości do 3,5 bloku.
  Cel musi być w zasięgu w chwili trafienia (40% zamachu). Trafienie zużywa
  jeden punkt trwałości narzędzia.

### Dzień, noc i sen

Pod minimapą znajdziesz godzinę, numer dnia, datę i porę roku. Zaczynasz
**1 marca**. Każdy z 12 miesięcy ma 7 dni. Rok trwa 84 doby, czyli
33 godziny i 36 minut bez snu i ręcznego przewijania czasu. Rok kalendarzowy
zmienia się 1 stycznia. Wiosna zaczyna się w marcu, lato w czerwcu,
jesień we wrześniu, a zima w grudniu. Roślinność stopniowo zmienia barwę.
Zimą na trawie i liściach widać szron. Drzewa, owoce i uprawy rosną
najszybciej latem, najwolniej zimą.

Pełna doba trwa 24 minuty gry. W dniu startu słońce wschodzi o 06:00
i zachodzi o 18:00. Długość dnia płynnie zmienia się od 10 godzin
na początku grudnia do 14 godzin na początku czerwca.
**T** zatrzymuje lub wznawia ruch nieba. Strzałkami **←** i **→** przesuniesz
czas ręcznie. Pauza zatrzymuje również upływ czasu świata.

Żeby przespać noc, rozpal palenisko i odbierz z niego potrawę. Wybierz pusty
slot, połóż się **Z** i kliknij palenisko **PPM**. Obudzisz się o 07:00
z pełną energią. Sen kosztuje trochę sytości i wody. Jeśli brakuje zapasów,
najpierw zjedz i napij się. W trakcie snu we wszystkich ogniskach i paleniskach upływa czas
palenia i pieczenia. Rośliny zachowują swój wiek. Zegar zatrzymany klawiszem
**T** pozostanie zatrzymany po przebudzeniu.

### Ognisko, palenisko i zapasy na wyprawę

Oba przepisy znajdziesz w **E → Warsztat → Obóz**.

| Miejsce | Składniki | Zapas opału | Mięso | Ryby |
| --- | --- | ---: | ---: | ---: |
| Ognisko | 2 otoczaki i 3 patyki | 60 s | 12 s | 8 s |
| Palenisko | 1 ognisko, 6 cegieł i 2 deski | 240 s | 6 s | 4 s |

1. Postaw ognisko lub palenisko w suchym miejscu i zostaw wolny blok nad nim.
   Kliknij **PPM** pustą dłonią, żeby otworzyć panel obok plecaka.
2. Wybierz opał i surowy składnik. Kora pali się przez 20 s, patyk przez
   30 s, gałąź przez 50 s, a deski przez 60 s. Możesz też kliknąć **PPM**
   z opałem lub surowym jedzeniem na pasku. W trybie kreatywnym **PPM**
   rozpala lub gasi ogień.
3. Paski pokazują pozostały opał i postęp pieczenia. Możesz odejść. Gdy
   ogień zgaśnie, dołóż opał, żeby dokończyć posiłek. **Zdejmij z rusztu**
   zwraca surowy składnik. Gotowe danie odbierz w panelu lub przez **PPM**.
   Przy pełnym plecaku jedzenie poczeka. Zapis zachowuje opał i postęp.
4. Żeby przenieść ognisko, opróżnij ruszt i rozbierz je. Do rozebrania
   paleniska potrzebny jest kilof. Niewykorzystany opał przepada.

Tylko palenisko umożliwia sen i ustawienie punktu odrodzenia. W jego
panelu wybierz **Ustaw tu odrodzenie** lub kliknij palenisko pustą ręką
przez **Shift + PPM**. Ogień nie musi się palić.
Zostaw obok suchą, pełną podłogę i miejsce dla stojącej postaci. Gra sprawdza
to ponownie przy odrodzeniu. Jeśli zabudujesz całe otoczenie, odrodzisz się
na polanie startowej. Powtórzenie skrótu lub rozbicie paleniska usuwa punkt.
W świecie możesz mieć jeden taki punkt i jedną niezależną flagę celu.

| Posiłek | Sytość | Woda |
| --- | ---: | ---: |
| Pieczeń | 38 | 0 |
| Pieczona ryba | 30 | 6 |
| Prowiant | 55 | 12 |

Prowiant przygotujesz w warsztacie z pieczeni i maliny lub z pieczonej ryby
i jagody. W obu przepisach zawijasz składniki w liście dowolnego gatunku.

Na **bukłak** potrzebujesz liny i skóry dzika, jelenia lub kozicy.
Wybierz pusty bukłak, spójrz na wodę z odległości do 4,5 bloku i użyj **PPM**.
Pełny bukłak mieści jedną porcję wody (+45). **PPM** z dala od skrzyni
i obu rodzajów ognia pozwala się napić. Pusty bukłak zostaje do ponownego użycia.
Gdy trzymasz stos, zostaw miejsce na drugi rodzaj bukłaków.

### Statystyki narzędzi

Wciśnij **E** i najedź na narzędzie w plecaku, na pasku, w skrzyni lub
na jego przepis w warsztacie. Okienko przy kursorze pokazuje obrażenia,
liczbę ataków na sekundę, odstęp między nimi, obrażenia na sekundę i
pozostałą trwałość. Uwzględnia atrybuty, rangę Walki i talent. Znika po
odsunięciu kursora.

| Narzędzie | Obrażenia krzemiennego | Obrażenia kamiennego | Odstęp bez premii |
|---|---:|---:|---:|
| Kilof | 2 | 3 | 0,60 s |
| Siekiera | 3 | 4 | 0,68 s |
| Łopata | 2 | 3 | 0,53 s |
| Miecz | 4 | 5 | 0,48 s |
| Sztylet | 2 | 3 | 0,32 s |

Pięść zadaje 1 obrażenie co 0,40 s. Bez premii prosty miecz pokonuje
zdrowego zająca dwoma ciosami, a dzika trzema.

Doświadczenie i mana są zapisywane osobno dla każdego świata.
Pasek nad zwierzęciem wskazuje jego bieżące zdrowie.
Portret pokazuje założoną czapkę lub hełm. Pod portretem widać tarczę z procentem ochrony i ikonami założonej zbroi.
Etykieta biomu znajduje się pod minimapą. Po wycelowaniu w blok u góry ekranu
pojawia się jego miniatura z nazwą. Przy niektórych blokach widać też stan,
np. czas pieczenia. Pasek pod celownikiem pokazuje postęp kopania lub zbioru.

Przy celowaniu i poruszaniu się liczy się szerokość pni i gałęzi drzew.
Przez prześwit obok pnia możesz wskazać blok za nim. Na poziomej kłodzie
staniesz na wysokości około dwóch trzecich bloku. Zwykłe bloki drewna
ustawione ręcznie zajmują pełny sześcian.

## Ekwipunek

**E** otwiera plecak (27 pól) i pasek (9 pól). W przetrwaniu po lewej są
**Postać**, **Rozwój** i **Warsztat**. W trybie kreatywnym dostępne są katalog
bloków i **Garderoba** bez kosztów. E lub Esc zamyka okno.

Najedź na przedmiot w plecaku, skrzyni lub na pasku, by zobaczyć jego
nazwę i właściwości. Jedzenie podaje wartość sytości i nawodnienia, jeśli je
uzupełnia. Pancerz pokazuje ochronę. W warsztacie każda ikona składnika ma
liczbę potrzebnych sztuk. Biała oznacza wystarczający zapas, czerwona brak.
Najedź na ikonę, aby sprawdzić nazwę i liczbę dostępnych sztuk.

**Warsztat** zawiera cztery kategorie. **Materiały** obejmują m.in. linę,
deski i skrzynię. **Krzemień** to podstawowe narzędzia. W **Obozie** znajdziesz
ognisko, palenisko, bukłak i prowiant. **Stacje** pozwalają zbudować dwa stoły.

| Stacja | Koszt | Receptury w menu stacji |
| --- | --- | --- |
| Stół narzędziowy | 6 desek, 2 otoczaki i lina | Części oraz kamienne narzędzia |
| Stół płatnerza | 6 desek, 4 bloki skały i lina | Ubrania, drewniane, skórzane i żelazne pancerze |

Postaw stół i kliknij go **PPM**. Przepisy stacji znajdziesz wyłącznie w jej
panelu obok plecaka. **Shift + PPM** pozwala stawiać bloki przy stole.
Jeśli gracz oddali się od stołu albo ktoś go rozbierze, panel się zamknie.

Materiały tworzą stosy do 64 sztuk. Sprzęt zajmuje osobne pola.

- Przytrzymaj LPM i przeciągnij stos albo kliknij źródło i cel. Zgodne stosy łączą się,
  różne zamieniają miejscami. Cyfry 1–9 wskazują cel na pasku.
- PPM wybiera połowę (w górę). Kolejne PPM na innym polu odkładają po jednej sztuce.
  Kliknij źródło ponownie, by anulować. Zaznaczenie nie wyjmuje przedmiotów z zapisu.
- Shift + LPM zakłada odzież lub zbroję, a pozostałe przedmioty przenosi między plecakiem i paskiem. Sortuj scala i układa tylko plecak.
- Katalog kreatywny pozwala zastąpić zawartość pola pełnym stosem (PPM: 1 sztuka).
  Obejmuje również patyki, otoczaki, kępy trawy, sadzonki i oba kierunki leżących pni.
  Wybierz ikonę, a następnie pole plecaka lub paska. Środkowy przycisk kopiuje wskazany blok.
- W przetrwaniu kliknij przepis lub użyj C/V. Przy braku miejsca surowce nie znikają.
- **Pierwszy kilof** wymaga krzemienia, patyka i liny. W nowym świecie
  znajdziesz po obu stronach miejsca startu krzemień, patyk i trzy kępy
  trawy. Przytrzymaj **LPM** przez 0,48 s na każdym znalezisku. Odłóż
  wcześniej narzędzie lub broń. Z trawy upleć linę w **Materiałach**.
  Następnie wybierz **Krzemień → Kilof**.
- Jeśli miejsce budowy zajmuje kępa trawy, **PPM** z blokiem zastąpi ją
  bez zbierania plonu. Dotyczy to też zasianej trawy. Gdy stawianie jest
  niemożliwe, trawa i materiał budowlany pozostają na miejscu.
- Kamień i jego odmiany, piaskowiec i cegły wymagają kilofa. Do drewna,
  desek i rozbierania skrzyń służy siekiera. Łopata przyspiesza kopanie
  ziemi, darni, piasku i śniegu. Miecz i sztylet ścinają liście. Sztylet
  pozwala wyciąć krzew. Tryb kreatywny omija wymagania.

- **Lasy:** dęby mają szerokie korony, brzozy jasną korę, a świerki piętra igliwia.
  Na płaskich odcinkach można znaleźć poziome pnie. Kłody każdego gatunku nadają się
  na deski, a różne liście można łączyć w przepisach na odzież.
- **Korony:** nowe drzewa tworzą piętra gałęzi z bocznymi odnogami. Liście wyrastają przy ścianach drewna. Po usunięciu ostatniego podparcia znikają sąsiednie naturalne liście, ale nie te postawione ręcznie.
- **Sadzenie:** przy rąbaniu powalonego drzewa z co najmniej trzema kłodami wypada jedna sadzonka danego gatunku.
  Użyj PPM na ziemi lub darni. Wiosną co 20 sekund aktywnej gry pojawia się kolejny etap:
  mały pień, wyższy pień i dorosłe drzewo. Zostaw wokół pnia po trzy pola i do 13 pól
  wysokości. Przeszkody lub gracz w miejscu wzrostu wstrzymują etap, a po odsłonięciu
  miejsca gra ponawia próbę. Postęp jest zapisywany. Limit: 256 rosnących sadzonek.
- **Ścinanie drzew:** w przetrwaniu przytrzymaj LPM z siekierą na naturalnym lub wyhodowanym pniu.
  Od miejsca cięcia przewraca się połączona część pnia z gałęziami i koroną.
  Cięcie kosztuje jedno użycie siekiery. Puść LPM. Drzewo pozostaje na ziemi,
  nie niszczy budowli i nie zadaje obrażeń. Shift + LPM (kucanie) nadal wycina
  pojedynczy blok w obu trybach.
- **Kreatywny:** kliknij LPM w pień nawet pustą ręką, aby przewrócić drzewo.
  Po upadku kliknij leżące drzewo, aby je usunąć bez łupów. Ręcznie postawione
  kłody nadal usuwa się pojedynczo.
- **Rąbanie:** wyceluj w leżące drzewo i przytrzymaj LPM z siekierą. Każde
  ukończone uderzenie kosztuje jedno użycie i odcina fragment od bliższego końca.
  Kłody, kora, patyki oraz liście z korony wypadają na ziemię. Podejdź, aby je zebrać.
  Możesz wrócić po resztę później, także po wczytaniu świata. Leżące pnie
  wygenerowane na mapie dają drewno, korę i patyki, ale nie mają korony.
- Gotowe narzędzie trafia do pierwszego wolnego pola. Przełóż je na pasek
  (Shift + klik lub przeciągnięcie), wybierz klawiszem 1–9 lub rolką myszy.
  Kolorowy pasek pod ikoną pokazuje pozostałą trwałość.
  Narzędzia nie łączą się w stosy. Możesz je wyrzucić, podnieść i schować w skrzyni.
- **Ulepszenie** wymaga stołu narzędziowego. W „Częściach narzędzi” wykonaj
  odpowiednią część z bloku skały. Ostrze sztyletu zrobisz też z krzemienia. Następnie
  wybierz narzędzie na stronie „Kamienne narzędzia” (głowica, patyk i lina). Kamienne narzędzie nie zastępuje prostego. Wystarcza
  na 96 użyć zamiast 12. Trwałość spada dopiero po udanym wydobyciu. Narzędzia mają
  osobne miejsca. Składniki i głowice można przenosić do skrzyni i wyrzucać, ale nie stawiać.
- Pęknięcia i odpryski pokazują postęp. Puszczenie LPM lub zmiana celu przerywa kopanie.
- Q wyrzuca jedną sztukę, Ctrl + Q cały stos. Podejdź do przedmiotu, by go zebrać.
  Leżące obok siebie stosy tego samego materiału łączą się do 64 sztuk.
  Przy pełnym plecaku wydobyty blok zostaje na ziemi. Limit: 256 stosów na świat;
  po jego osiągnięciu gra blokuje wyrzucanie i nie usuwa bloku, jeśli nie ma gdzie go umieścić.

### Garderoba

Postać zaczyna w białych slipach. Kobiecy model ma też biały stanik. Zmiana płci i kolorów nie zmienia statystyk.
Kliknij recepturę przy **stole płatnerza**, aby wytworzyć przedmiot. W zakładce **Postać**
przeciągnij go na odpowiednie pole: ubrania po lewej, pancerz po prawej. Od góry:
głowa, tułów, nogi, stopy. Kliknij założoną część, by ją zdjąć, lub przeciągnij do plecaka.
Przy wymianie dotychczasowa część trafia na miejsce nowej. Sprzęt można chować w skrzyni,
wyrzucać i podnosić.

- Ubrania: liście i lina, 3% ochrony za część. Kolor tuniki wybierasz w edytorze.
- Drewniany pancerz wymaga desek i dwóch lin. Każda część daje 10% ochrony.
- Skórzany pancerz wymaga skór lub futer oraz dwóch lin. Każda część daje 12% ochrony.
- Żelazo: zużywa odpowiednią drewnianą część z plecaka lub paska oraz żelazo, 14% za część.
  Wydobywaj kilofem naturalny kamień na Y ≤ −5. Około co trzeci blok daje żelazo,
  które trafia bezpośrednio do garderoby. Odtworzenie bloku nie odnawia złoża.
- Ubrania i jedna warstwa pancerza sumują się (maksymalnie 68%). Ułamki ochrony
  przed atakami i upadkami przechodzą na kolejne trafienia.

## Skrzynie

- Po wycelowaniu w skrzynię u góry ekranu zobaczysz liczbę zajętych pól.
- W przetrwaniu wybierz **Warsztat → Materiały → Skrzynia**. Potrzebujesz 8 desek.
  W kreatywnym wybierz skrzynię z katalogu. Postaw ją jak zwykły blok.
- PPM na skrzyni otwiera 27 pól magazynu obok plecaka. Aby zamiast otwierania
  postawić blok przy skrzyni, przytrzymaj klawisz kucania (domyślnie Shift).
- LPM przenosi, PPM dzieli stos lub odkłada sztukę. Shift + LPM przenosi między
  magazynem i ekwipunkiem. Oba panele można niezależnie sortować.
- „Odłóż zapasy” opróżnia tylko plecak, nie pasek. „Zabierz wszystko” przenosi
  tyle, ile zmieści się w ekwipunku. Reszta pozostaje na miejscu.
- E lub Esc zamyka okno. Przed rozbiciem skrzyni trzeba wyjąć jej zawartość.
