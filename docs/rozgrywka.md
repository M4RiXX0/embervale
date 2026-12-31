# Przewodnik gracza

[Powrót do README i tabeli sterowania](../README.md)

## Edytor postaci

W menu głównym wybierz **Edytuj postać**. Dostępne rasy to człowiek, elf,
mroczny elf, krasnolud, półelf, niziołek (półkrasnolud) i półmroczny elf. Wybierz płeć i kolory.
Strzałkami dostosujesz fryzurę, kształt oczu, usta i detale twarzy, np. piegi,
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

## Światy i tryby

**Nowy świat** otwiera formularz nazwy i parametrów. Nazwa może mieć do 24 znaków,
w tym polskie litery, cyfry i spacje. Enter tworzy świat przy aktywnym polu nazwy.
Puste pole nadaje nazwę „Nowy świat” lub „New World” zgodnie z językiem gry.
Jeśli nazwa jest zajęta, gra wybiera pierwszy wolny numer, np. „Las (1)”, „Las (2)”.
**Kontynuuj** wczytuje ostatnio zapisany świat. **Moje światy** pokazuje wszystkie zapisy
od najnowszego, po pięć na stronę. Nie ma stałego limitu miejsc. **Nazwa** zmienia tytuł.
**Usuń** po potwierdzeniu przenosi zapis do kosza. Z kosza można go przywrócić lub
po kolejnym potwierdzeniu usunąć trwale. Kopie `.bak` pozostają na dysku.

### Sterowanie i mapa

W menu **Sterowanie** kliknij skrót, naciśnij nowy klawisz i wybierz **Zastosuj**.
Zajęte klawisze zamieniają się miejscami. Esc anuluje przypisywanie. Zmiany trafiają do `controls.ron`.
Minimapa pokazuje teren z północą u góry i kierunek patrzenia gracza.
**M** otwiera mapę okolicy (320 × 320 bloków). M lub Esc zamyka mapę.
**F1** ukrywa lub przywraca HUD oraz model gracza. Oba skróty można zmienić w ustawieniach.
Mysz, Esc, cyfry 1–9 i skrót M w pauzie pozostają stałe. Jeżeli starsza konfiguracja
używa 8 lub 9 do innej akcji, zachowuje ona pierwszeństwo do zmiany przypisania.

### Zapisywanie gry

Każdy świat ma własne losowe ziarno, teren, stan gracza, tryb, ekwipunek i słońce.
**Esc**, potem **M** zapisuje i wraca do wyboru. F5 zapisuje ręcznie.
Gra zapisuje również przy tworzeniu, co 30 s gry, przy Esc i na żądanie zamknięcia okna.
Nie zamykaj procesu siłą. Gra przechowuje światy w katalogu `saves-v18`.
Nowe pliki mają format `world-N-HEX.ron`, gdzie HEX to bajty UTF-8 nazwy zapisane
szesnastkowo. Nie zmieniaj nazw ręcznie. Kosz używa rozszerzenia `.trash`.
Nie uruchamiaj kilku instancji na tych samych zapisach.

### Biomy i woda

Wybierz **Nowy świat**, aby odkryć nowe pasma górskie, hale, mokradła i uroczyska. Wcześniejsze zapisy v18
zachowują dotychczasową rzeźbę terenu, rozmieszczenie drzew i budowle.
Nazwa biomu pojawia się pod minimapą i na mapie **M**.

- Na polanie i w brzezinie rosną maki, chabry, stokrotki i maliny.
  Las mieszany oraz bór świerkowy mają gęstsze korony, paprocie, borowiki i jagody.
  W gęstych partiach lasu szukaj grzybów, pod świerkami kęp jagód,
  a w podszycie brzeziny paproci i malin.
- Przy starcie znajdziesz równy teren pod bazę. Na dużych mapach środek polany
  ma co najmniej 13 × 13 bloków wolnych od drzew. Poza polaną szukaj łagodnych
  tarasów. Dalej od startu rosną pasma górskie z uskokami i ostańcami.
  Nad granicą lasu leżą hale, a na grzbietach śnieg przeplata się z odkrytą skałą.
  Na halach wypatruj szarotek i wrzosu. Wrzos rośnie też na prześwitach w borze.
  Małe światy mogą nie pomieścić wszystkich siedlisk.
- W ścianach klifów widać warstwy wapienia i łupku oraz granit i żyły bazaltu.
  Każdą skałę można wydobyć kilofem i wykorzystać do budowania. Warsztat
  przyjmuje je także razem jako kamień do cegieł i części narzędzi. Piaskowiec
  pozostaje oddzielnym materiałem. Żelaza szukaj w zwykłym kamieniu od Y = −5 w dół.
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
- W przetrwaniu **PPM** na dojrzałym krzewie daje trzy owoce. Kolejny zbiór
  jest możliwy po 75 sekundach gry. Zapis przechowuje pozostały czas.
  Wybierz owoce na pasku i naciśnij **PPM** z dala od krzewu i skrzyni.
  Malina przywraca 3 punkty zdrowia i 2 energii, a jagoda 1 zdrowia i 5 energii.
  Rośliny można też zebrać w całości **LPM** i postawić **PPM** na suchym podłożu.

### Obserwacja zwierząt i polowanie

Wyceluj w zwierzę z odległości do 18 bloków, żeby zobaczyć jego nazwę i zdrowie.
Skradanie zmniejsza o połowę dystans, z którego spokojne zwierzę zauważa gracza.
Zbliż się na 3,5 bloku i przytrzymaj **LPM**. Możesz uderzyć pięścią albo
wybrać na pasku miecz lub sztylet. Utrzymaj celownik na zwierzęciu do momentu
trafienia. W przetrwaniu możesz też wybrać **Iskrę** i rzucić ją klawiszem **R**.
Celuj w tułów lub głowę. Kamień i inne stałe przeszkody zatrzymują atak.

Trafione zwierzę i jego grupa uciekają. Zwierzęta nie atakują gracza.
W trybie kreatywnym wystarczy jeden cios. Polowanie daje materiały bez XP.

| Zwierzę | HP | Gdzie go szukać | Łup |
|---|---:|---|---|
| Lis | 4 | Las mieszany, brzezina, bór świerkowy i polana. Ściga zające. | 1 mięso, 1 futro, 1 kość |
| Dzik | 10 | Las mieszany, brzezina i mokradła. Bywa w małych grupach. | 4 mięsa, 2 skóry, 2 kości, 2 kły |
| Zając | 2 | Polana, brzezina, bór świerkowy i hale. Ucieka przed lisem. | 1 mięso, 1 futro, 1 kość |
| Kozica | 7 | Hale i skalne lub zaśnieżone półki w górach. | 2 mięsa, 1 skóra, 2 kości, 2 rogi |
| Sarna | 6 | Polana, brzezina, las mieszany i bór świerkowy. Jest szczególnie płochliwa. | 3 mięsa, 2 skóry, 2 kości |
| Okoń | 2 | Ławice w jeziorach o głębokości co najmniej dwóch bloków. | 1 ryba, 2 łuski |
| Śledź | 1 | Ocean, pod powierzchnią wody, także nad głębokim dnem. | 1 ryba, 1 łuska |

Podejdź do łupów, żeby je zebrać. W wodzie zdobycze wypływają na powierzchnię.
Jeśli plecak jest pełny, zostaną w świecie. Gdy zabraknie miejsca na kolejne
stosy na ziemi, zbierz część przedmiotów przed zadaniem ostatniego ciosu.
Mięso i ryby są surowe i nie można ich teraz zjeść. Po wczytaniu świata
populacja odtwarza się na nowo, a niezebrane łupy pozostają w zapisie.

W **uroczysku** rozpoznasz chłodny odcień trawy, brzozy ze świerkami i skupiska
chabrów i grzybów. Tylko tam latają świetliki i tylko tam w przetrwaniu można
spotkać wrogie widmo. Wyjście z uroczyska kończy pościg. Zaklęcie **Świetlik**
działa we wszystkich biomach. Starsze generatory nie tworzą uroczysk.

### Grafika, ładowanie i pauza

**Ustawienia** w menu głównym i pauzie zmieniają zasięg widoku (2–24 chunki),
pionowe pole widzenia (40–100°), cienie, synchronizację pionową i limit FPS.
Domyślnie limit jest wyłączony. Wybierz 45 lub 60 FPS, żeby ograniczyć obciążenie
podczas gry. W bezczynnych menu gra sama zmniejsza częstotliwość odświeżania.
Przycisk **Zastosuj** zapisuje wybór dla wszystkich światów w pliku `graphics.ron`.
**Anuluj** i Esc odrzucają zmiany. Przywrócenie domyślnych też wymaga zatwierdzenia.

**Filtrowanie cieni** pozwala wybrać filtr sprzętowy 2×2 lub Gaussian.
Chmury, mgłę i bloom włączasz osobno. Szczegóły opisują [ustawienia grafiki](graphics.md).

Pasek podczas wejścia do gry pokazuje liczbę przygotowanych siatek chunków
w początkowym obszarze widoku, bez ponownego liczenia kopii w pętli.
Esc i utrata fokusu zatrzymują grę. W pauzie możesz zapisać świat, zmienić
ustawienia, sprawdzić sterowanie, wznowić grę lub zapisać i wrócić do menu.

### Rozmiar i granice nowego świata

Wybierz **Nowy świat**, tryb, rodzaj granicy i jednostkę (1 chunk = 16 kratek na osi).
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

- Gra obsługuje wyłącznie format v18. Zapis zawiera zmiany względem terenu i lasu generowanych z ziarna.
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
  w 4 kamienne cegły. Wysoki upadek zadaje obrażenia. Po utracie całego zdrowia lub
  wypadnięciu z mapy odradzasz się na środku, zachowując zasoby.

## Rozwój w przetrwaniu — E → Rozwój

Za każde 100 XP dostajesz poziom. Pierwsze 60 awansów daje po 2 punkty.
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

Co 5 wykonanych narzędzi, dojrzałych zbiorów lub pokonanych widm rośnie ranga
odpowiedniej umiejętności (maks. 10). Każda ranga Rzemiosła zwiększa tempo pracy
pasującym narzędziem o 2,5%, Uprawy przyspiesza wzrost o 3%, a Walki atak o 1%.
Nagrody XP za zbiory i wytwarzanie maleją wraz z odpowiednią rangą.

## Magia w przetrwaniu — koło zaklęć

Przytrzymaj środkowy przycisk myszy, przesuń wskaźnik na sektor i puść przycisk.
Środek i zablokowane sektory pozostawiają poprzedni wybór. **R** rzuca czar.
Medalion pokazuje ikonę, skrót i odliczanie. Czary odnawiają się niezależnie:
Iskra 0,6 s, Świetlik 1 s, Osłona 4 s, Leczenie 5 s. Nieudana próba nie zużywa many.

| Zaklęcie | Intelekt | Magia | Koszt | Działanie |
|---|---:|---:|---:|---|
| Iskra | 2 | 1 | 3 MP | Pocisk leci do 15 bloków, zadaje 6 obrażeń + 1 za każde 2 punkty Intelektu. Zatrzymuje się na stałych blokach. |
| Świetlik | 1 | 1 | 2 MP | Rozjaśnia powierzchnie terenu do 8 bloków od gracza przez 45 s. Nie rzuca cieni. |
| Osłona | 1 | 2 | 4 MP | Blokuje jeden atak widma w ciągu 12 s. Nie chroni przed upadkiem. |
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
  Po maksymalnie 45 sekundach gry pojawiają się złote kłosy. Zbierz je LPM (+1–6 XP, 3 kępy).
  Wcześniejszy zbiór zwraca jedną sadzonkę bez XP. Zniszczenie podłoża niszczy uprawę.
  Możesz mieć do 256 upraw. Wzrost zatrzymuje się w menu, a zapis pamięta wiek roślin.
- **Walka**: latające widmo ma 12 HP i atakuje z bliska. Celuj i przytrzymaj LPM
  w odległości do 3,5 bloku. Bazowo miecz zadaje 6 obrażeń co 0,48 s, sztylet 4 co 0,29 s, pięść 2 co 0,4 s. Cel musi być w zasięgu w chwili trafienia (40% zamachu).
  Miecz lub sztylet trzeba wybrać na pasku. Broń zużywa się przy trafieniu. Pokonanie widma daje 30 XP.
  Spotkania są tymczasowe, po wczytaniu świata widma pojawiają się na nowo.

Doświadczenie i mana są zapisywane osobno dla każdego świata.
Pasek nad widmem wskazuje jego bieżące zdrowie.
Portret pokazuje założoną czapkę lub hełm. Pod portretem widać tarczę z procentem ochrony i ikonami założonej zbroi.
Etykieta biomu znajduje się pod minimapą. Po wycelowaniu w blok u góry ekranu
pojawia się jego miniatura z nazwą i podpowiedzią o dostępnej akcji.
Pasek postępu wydobycia pojawia się pod celownikiem.

Przy celowaniu i poruszaniu się liczy się szerokość pni i gałęzi drzew.
Przez prześwit obok pnia możesz wskazać blok za nim. Na poziomej kłodzie
staniesz na wysokości około dwóch trzecich bloku. Zwykłe bloki drewna
ustawione ręcznie zajmują pełny sześcian.

## Ekwipunek

**E** otwiera plecak (27 pól) i pasek (9 pól). Po lewej są zakładki **Postać**, **Rozwój** (przetrwanie)
i **Warsztat**. Strzałki zmieniają strony: materiały, części, narzędzia proste,
narzędzia kamienne, ubrania, drewno i żelazo. W trybie kreatywnym dostępne są
trzy ostatnie strony bez kosztów. E lub Esc zamyka okno.
W grze widać animowaną rękę z wybranym blokiem, a w przetrwaniu także portret, poziom, ochronę i trzy paski zasobów.
Materiały łączą się w stosy do 64 sztuk. Sprzęt zajmuje osobne pola. Pustą ręką możesz kopać, ale nie stawiać bloków.

- LPM: przeciągnij stos albo kliknij źródło i cel. Zgodne stosy łączą się,
  różne zamieniają miejscami. Cyfry 1–9 wskazują cel na pasku.
- PPM wybiera połowę (w górę); kolejne PPM na innym polu odkładają po jednej sztuce.
  Kliknij źródło ponownie, by anulować. Zaznaczenie nie wyjmuje przedmiotów z zapisu.
- Shift + LPM zakłada odzież lub zbroję, a pozostałe przedmioty przenosi między plecakiem i paskiem. Sortuj scala i układa tylko plecak.
- Katalog kreatywny pozwala zastąpić zawartość pola pełnym stosem (PPM: 1 sztuka).
  Obejmuje również patyki, otoczaki, kępy trawy, sadzonki i oba kierunki leżących pni.
  Wybierz ikonę, a następnie pole plecaka lub paska. Środkowy przycisk kopiuje wskazany blok.
- W przetrwaniu kliknij przepis lub użyj C/V. Przy braku miejsca surowce nie znikają.
- **Pierwszy kilof:** zbierz LPM patyk, 2 otoczaki i 3 kępy trawy. Na nowej mapie po obu
  stronach punktu startowego leży po komplecie. Poza nimi losowe otoczaki pojawiają się na ok. 2,4% dostępnych pól trawiastych, częściej na skałach. Znaleziska nie blokują ruchu i nie odrastają.
  W ekwipunku (domyślnie E) w warsztacie zrób linę z trawy, potem wybierz kilof na stronie „Proste narzędzia”.
- Kamień i jego odmiany, piaskowiec i cegły wymagają kilofa, drewno, deski i rozbijanie skrzyni — siekiery.
  Łopata przyspiesza kopanie ziemi, darni, piasku i śniegu, miecz ścina liście, sztylet trawę i liście
  zależnie od wybranego narzędzia. Tryb kreatywny omija wymagania.
- **Lasy:** dęby mają szerokie korony, brzozy jasną korę, a świerki piętra igliwia.
  Na płaskich odcinkach można znaleźć poziome pnie. Kłody każdego gatunku nadają się
  na deski, a różne liście można łączyć w przepisach na odzież.
- **Korony:** nowe drzewa tworzą piętra gałęzi z bocznymi odnogami. Liście wyrastają przy ścianach drewna. Po usunięciu ostatniego podparcia znikają sąsiednie naturalne liście, ale nie te postawione ręcznie.
- **Sadzenie:** przy rąbaniu powalonego drzewa z co najmniej trzema kłodami wypada jedna sadzonka danego gatunku.
  Użyj PPM na ziemi lub darni. Co 20 sekund aktywnej gry pojawia się kolejny etap:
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
  Kolorowy pasek pokazuje zużycie. Po zmianie przedmiotu przez 2,2 sekundy
  widać jego nazwę oraz, w przypadku narzędzi, liczbę pozostałych użyć.
  Narzędzia nie łączą się w stosy. Możesz je wyrzucić, podnieść i schować w skrzyni.
- **Ulepszenie:** na stronie „Części narzędzi” wykonaj odpowiednią część (1 blok kamienia), potem
  wybierz narzędzie na stronie „Kamienne narzędzia” (głowica, patyk i lina). Kamienne narzędzie nie zastępuje prostego. Wystarcza
  na 96 użyć zamiast 12. Trwałość spada dopiero po udanym wydobyciu. Narzędzia mają
  osobne miejsca; składniki i głowice można przenosić do skrzyni i wyrzucać, ale nie stawiać.
- Pęknięcia i odpryski pokazują postęp. Puszczenie LPM lub zmiana celu przerywa kopanie.
- Q wyrzuca jedną sztukę, Ctrl + Q cały stos. Podejdź do przedmiotu, by go zebrać.
  Leżące obok siebie stosy tego samego materiału łączą się do 64 sztuk.
  Przy pełnym plecaku wydobyty blok zostaje na ziemi. Limit: 256 stosów na świat;
  po jego osiągnięciu gra blokuje wyrzucanie i nie usuwa bloku, jeśli nie ma gdzie go umieścić.

### Garderoba

Postać zaczyna w białych slipach; kobiecy model ma też biały stanik. Zmiana płci i kolorów nie zmienia statystyk.
Kliknij recepturę w **Warsztacie**, aby wytworzyć przedmiot. W zakładce **Postać**
przeciągnij go na odpowiednie pole: ubrania po lewej, pancerz po prawej. Od góry:
głowa, tułów, nogi, stopy. Kliknij założoną część, by ją zdjąć, lub przeciągnij do plecaka.
Przy wymianie dotychczasowa część trafia na miejsce nowej. Sprzęt można chować w skrzyni,
wyrzucać i podnosić.

- Ubrania: liście i lina, 3% ochrony za część. Kolor tuniki wybierasz w edytorze.
- Drewno: deski i dwie liny, 10% za część.
- Żelazo: zużywa odpowiednią drewnianą część z plecaka lub paska oraz żelazo, 14% za część.
  Wydobywaj kilofem naturalny kamień na Y ≤ −5. Około co trzeci blok daje żelazo,
  które trafia bezpośrednio do garderoby. Odtworzenie bloku nie odnawia złoża.
- Ubrania i jedna warstwa pancerza sumują się (maksymalnie 68%). Ułamki ochrony
  przed atakami i upadkami przechodzą na kolejne trafienia.

## Skrzynie

- Panel u góry pokazuje nazwę bloku, trwałość pasującego narzędzia i postęp kopania.
  Przy skrzyni pokazuje liczbę zajętych pól bez otwierania magazynu.
- W przetrwaniu kliknij trzeci przepis w ekwipunku: **8 desek → 1 skrzynia**.
  W kreatywnym wybierz skrzynię z katalogu. Postaw ją jak zwykły blok.
- PPM na skrzyni otwiera 27 pól magazynu obok plecaka. Aby zamiast otwierania
  postawić blok przy skrzyni, przytrzymaj klawisz kucania (domyślnie Shift).
- LPM przenosi, PPM dzieli stos lub odkłada sztukę. Shift + LPM przenosi między
  magazynem i ekwipunkiem. Oba panele można niezależnie sortować.
- „Odłóż zapasy” opróżnia tylko plecak, nie pasek. „Zabierz wszystko” przenosi
  tyle, ile zmieści się w ekwipunku. Reszta pozostaje na miejscu.
- E lub Esc zamyka okno. Przed rozbiciem skrzyni trzeba wyjąć jej zawartość.
