# Embervale

Jednoosobowy prototyp voxelowy w Rust. Menu i gra korzystają z Bevy 0.17.3
i wgpu, bez przeglądarki. Renderer dopuszcza natywne backendy `Backends::PRIMARY`
(m.in. Vulkan, DX12 i Metal). Testy lokalne: Linux. Menu używa kamery 2D,
ilustracji z `assets/ui/menu` i fontu Lato Bold (`assets/ui/menu/Lato-license.txt`). Menu uruchamia w pętli `audio/music/ember.mp3`; odtwarzanie zatrzymuje się po wejściu do świata.
Podgląd postaci używa osobnej kamery 3D. Teren pojawia się dopiero po wyborze świata.

Ten plik opisuje obecny stan prototypu. Docelową wizję gry (technika, magia,
drużyny, dungeony) opisuje [DESIGN.md](DESIGN.md).

## Język / Language

Wybierz **Polski** lub **English** na dole menu głównego albo w pauzie (Esc).
Zmiana działa od razu we wszystkich światach. Domyślny język to polski.
Ustawienie `language.ron` znajduje się obok ustawień grafiki w katalogu danych.

Select **English** or **Polski** in the main menu or the pause menu (Esc).
The language is saved separately from your worlds. Custom world names never change.

Pliki tłumaczeń: `assets/i18n/pl.ron` i `assets/i18n/en.ron`. Po edycji przełącz
język na drugi i z powrotem lub uruchom grę ponownie. Instrukcje dla osób
rozwijających grę: `CONTRIBUTING.md` w repozytorium.

## Edytor postaci

W menu głównym wybierz **Edytuj postać**. Dostępne rasy to człowiek, elf,
mroczny elf, krasnolud, półelf, niziołek (półkrasnolud) i półmroczny elf. Wybierz płeć, próbki kolorów
i obracaj model przyciskami `<` i `>`. **Zapisz postać** ustawia wygląd we
wszystkich światach (`character.ron` w katalogu danych). Esc lub **Anuluj**
porzuca zmiany. Rasa zmienia wygląd, wysokość oczu i postaci oraz limity HP/MP.
Stare profile wilkoczłeka, orka i smoczego ludu (także gnoma) są odczytywane odpowiednio jako
półelf, niziołek (półkrasnolud) i półmroczny elf z zachowaniem wyboru kolorów.
W ekwipunku model pokazuje założoną zbroję. Ręce postaci mają prosty, kanciasty
kształt bez osobnych palców. W widoku pierwszoosobowym przedmiot jest przypięty do prawej dłoni postaci.
Oba ramiona obracają się w barkach. Lewa ręka lekko kołysze się w spoczynku, a w marszu porusza się przeciwnie do lewej nogi. Spójrz w dół, żeby zobaczyć tułów,
nogi i założone ubrania. Bloki są trzymane z boku, narzędzia mają grubość nadaną
według obrysu ikony, a inne przedmioty pokazują tę samą grafikę co w plecaku.

## Uruchamianie

W katalogu z `Cargo.toml` (Rust 2024, narzędzia Cargo):

```sh
cargo run --locked --release
```

Po pierwszej kompilacji zależności kolejne uruchomienia są szybsze.
Do lepszej wydajności gry użyj `cargo run --release` (osobna, dłuższa kompilacja).
Wymagany jest zgodny sterownik GPU (na Linuksie Vulkan) i sesja graficzna.
Wydanie przenośne: umieść `assets` obok pliku `embervale` lub `embervale.exe`.
Nie trzeba uruchamiać gry z katalogu projektu. Wersja źródłowa korzysta z danych
projektu, dzięki czemu zachowuje dotychczasowe zapisy Blockcrafta.

| System | Grafika i budowanie | Domyślny katalog danych w wydaniu z paczki |
|---|---|---|
| Windows | DX12 lub Vulkan, Rust MSVC i Visual Studio Build Tools z C++ | `%LOCALAPPDATA%\\Embervale` |
| macOS | Metal, Rust i Xcode Command Line Tools | `~/Library/Application Support/Embervale` |
| Linux | Vulkan, X11 lub Wayland, pkg-config i biblioteki deweloperskie okien | `$XDG_DATA_HOME/Embervale` lub `~/.local/share/Embervale` |

Jeżeli obok `assets` jest `portable.txt`, katalog `saves-v18` lub `Cargo.toml`, dane są
zapisywane lokalnie obok zasobów. Możesz wymusić inny katalog zmienną `EMBERVALE_DATA`.
Przenieś do niego `saves-v18`, `graphics.ron` i `controls.ron`, aby zachować postęp i ustawienia.

## Instalatory i archiwa przenośne

Na GitHubie otwórz **Actions → Embervale desktop**, wybierz zakończony przebieg
i pobierz plik z sekcji **Artifacts**. Workflow działa po pushu, dla pull requestów
i ręcznie przez **Run workflow**. Nie publikuje wydań ani nie podpisuje plików.

- **Windows x64:** uruchom `Embervale-…-Windows-x64-Setup.exe`. Instalator PL/EN
  tworzy skrót w menu Start i opcjonalnie na pulpicie. Instaluje grę tylko dla
  bieżącego użytkownika w `%LOCALAPPDATA%\Programs\Embervale`. Usuń ją przez
  ustawienia aplikacji Windows. Zapisy pozostają poza katalogiem instalacji.
- **Linux amd64:** w katalogu pobierania wykonaj np. `sudo apt install ./embervale_0.1.0_amd64.deb`
  (dopasuj wersję). Uruchom z menu gier lub poleceniem `embervale`. Usuwanie:
  `sudo apt remove embervale`. Paczka CI powstaje na Ubuntu 24.04; starsze systemy
  mogą wymagać lokalnej kompilacji z powodu wersji bibliotek systemowych.
- **Bez instalacji:** wypakuj całe archiwum `*-portable.zip` (Windows) lub
  `*-portable.tar.gz` (Linux, macOS). Uruchom plik wykonywalny w katalogu `Embervale`.
  Jeżeli chcesz trzymać zapisy przy grze, utwórz tam pusty plik `portable.txt`.

Do podmiany tekstur najwygodniejsza jest wersja przenośna. Aktualizacja instalacji
może nadpisać zmienione pliki `assets`.

### Budowanie paczek lokalnie

Potrzebujesz Pythona 3.11+ oraz narzędzi dla danego systemu: na Ubuntu/Debianie
`dpkg-dev`, `binutils` i `desktop-file-utils`, na Windows x64 Inno Setup 6.3+
z polskim tłumaczeniem (kompilator `ISCC.exe` w PATH lub standardowym katalogu).

```sh
cargo build --locked --release
python3 tools/package.py
```

Na Windows użyj `py -3 tools/package.py`. Skrypt pakuje natywny program z
`target/release`, zasoby i README. Wyniki trafiają do `target/packages`, numer
wersji pochodzi z `Cargo.toml`. Przed kolejnym wydaniem zwiększ wersję i zaktualizuj
`Cargo.lock`.

## Światy i tryby

**Nowy świat** otwiera formularz nazwy i parametrów. Nazwa może mieć do 24 znaków,
w tym polskie litery, cyfry i spacje. Enter tworzy świat przy aktywnym polu nazwy.
Puste pole nadaje nazwę „Nowy świat” lub „New World” zgodnie z językiem gry.
Jeśli nazwa jest zajęta, gra wybiera pierwszy wolny numer, np. „Las (1)”, „Las (2)”.
**Kontynuuj** wczytuje ostatnio zapisany świat. **Moje światy** pokazuje wszystkie zapisy
od najnowszego, po pięć na stronę. Nie ma stałego limitu miejsc. **Nazwa** zmienia tytuł.
**Usuń** po potwierdzeniu przenosi zapis do kosza. Z kosza można go przywrócić lub
po kolejnym potwierdzeniu usunąć trwale. Kopie `.bak` pozostają na dysku.
W **Sterowanie** kliknij skrót, naciśnij nowy klawisz i wybierz **Zastosuj**.
Zajęte klawisze zamieniają się miejscami. Esc anuluje przypisywanie. Zmiany trafiają do `controls.ron`.
**M** otwiera mapę okolicy (320 × 320 bloków). M lub Esc zamyka mapę.
**F1** ukrywa lub przywraca HUD oraz model gracza. Oba skróty można zmienić w ustawieniach.
Mysz, Esc, cyfry 1–9 i skrót M w pauzie pozostają stałe. Jeżeli starsza konfiguracja
używa 8 lub 9 do innej akcji, zachowuje ona pierwszeństwo do zmiany przypisania.
Każdy świat ma własny losowy seed, teren, stan gracza, tryb, ekwipunek i słońce.
**Esc**, potem **M** zapisuje i wraca do wyboru. F5 zapisuje ręcznie.
Gra zapisuje również przy tworzeniu, co 30 s gry, przy Esc i na żądanie zamknięcia okna.
Nie zamykaj procesu siłą. Nowy generator używa osobnego katalogu `saves-v18`.
Nowe pliki mają format `world-N-HEX.ron`, gdzie HEX to bajty UTF-8 nazwy zapisane
szesnastkowo. Nie zmieniaj nazw ręcznie. Kosz używa rozszerzenia `.trash`.
Nie uruchamiaj kilku instancji na tych samych zapisach.

### Biomy i woda

Wybierz **Nowy świat**, aby włączyć generator biomów. Wcześniejsze zapisy v18
zachowują dotychczasową rzeźbę terenu, rozmieszczenie drzew i budowle.
Nazwa biomu pojawia się pod minimapą i na mapie **M**.

- Na polanie i w brzezinie rosną maki, chabry, stokrotki i maliny.
  Las mieszany oraz bór świerkowy mają gęstsze korony, paprocie, borowiki i jagody.
  Najwyższe szczyty pokrywa śnieg.
- Na północ od punktu startu znajduje się jezioro, a w małym świecie staw.
  Wzdłuż piaszczystych brzegów rosną trzciny. Pod piaskiem można wydobyć
  piaskowiec. W warsztacie z 4 bloków piasku zrobisz 4 bloki piaskowca.
- Tafla jezior i oceanu leży na **Y = 0**. Jasny turkus na mapie oznacza
  płyciznę, a granat głębinę. Płyń klawiszami ruchu, przytrzymaj **Spację**,
  aby wypłynąć lub wyjść na brzeg, albo **lewy Shift**, aby zanurkować.
  Po puszczeniu klawiszy postać wypływa. Blok wypiera wodę w zajętej komórce.
  Woda pozostaje w naturalnych zbiornikach i nie rozlewa się do wykopów obok.
- W przetrwaniu **PPM** na dojrzałym krzewie daje trzy owoce. Kolejny zbiór
  jest możliwy po 75 sekundach gry. Zapis przechowuje pozostały czas.
  Wybierz owoce na pasku i naciśnij **PPM** z dala od krzewu i skrzyni.
  Malina przywraca 3 punkty zdrowia i 2 energii, a jagoda 1 zdrowia i 5 energii.
  Rośliny można też zebrać w całości **LPM** i postawić **PPM** na suchym podłożu.

### Grafika, ładowanie i pauza

**Ustawienia** w menu głównym i pauzie zmieniają zasięg widoku (2–24 chunki),
pionowe pole widzenia (40–100°), cienie, synchronizację pionową i limit FPS.
Domyślnie limit jest wyłączony. Wybierz 45 lub 60 FPS, żeby ograniczyć obciążenie
podczas gry. W bezczynnych menu gra sama zmniejsza częstotliwość odświeżania.
Przycisk **Zastosuj** zapisuje wybór dla wszystkich światów w pliku `graphics.ron`.
**Anuluj** i Esc odrzucają zmiany. Przywrócenie domyślnych też wymaga zatwierdzenia.

**Lżejsze efekty** (domyślnie włączone) używają własnego nieba z shaderem WGSL
i sprzętowego filtrowania cieni. Po wyłączeniu przełącznika gra używa atmosfery Bevy
i filtrowania Gaussian. **Chmury** sterują kryciem chmur we własnym niebie, a **Bloom**
jest osobnym przełącznikiem (domyślnie wyłączonym). **Jakość obrazu** niezależnie
włącza MSAA 4× i mapę cieni 2048 px; tryb wydajności ustawia MSAA Off i mapę 1024 px.
Zmiany zatwierdzasz przyciskiem **Zastosuj**.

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
Żółty pasek pod maną pokazuje energię także przy pełnym zapasie. Po wyczerpaniu
staje się czerwony na 3 s. Bazowo masz 10 pkt. Energia wraca w tempie 1,2 pkt/s, przy
kucaniu 1,32 (×1,1), siedzeniu **X** 1,5 (×1,25), leżeniu **Z** 1,8 (×1,5).
Ponowny nacisk, ruch lub skok kończy odpoczynek, jeśli można wstać. Trzeba
odzyskać 2 punkty przed kolejnym sprintem. Tryb kreatywny nie ma tego limitu.

Co 5 wykonanych narzędzi, dojrzałych zbiorów lub pokonanych widm rośnie ranga
odpowiedniej umiejętności (maks. 10). Każda ranga Rzemiosła zwiększa tempo pracy
pasującym narzędziem o 2,5%, Uprawy przyspiesza wzrost o 3%, a Walki atak o 1%.
Nagrody XP za zbiory i wytwarzanie maleją wraz z odpowiednią rangą.

Podgląd bez użycia własnego świata: `cargo run --locked -- --smoke-test --training-view`.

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

Nowa postać zaczyna bez czarów. Pierwsze odblokowane zaklęcie pojawi się w medalionie. Świat zapamiętuje wybór czaru, nie trwające efekty.
Podgląd: `cargo run --locked -- --smoke-test --spellbook-view`.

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


W przetrwaniu w lewym górnym rogu są paski życia (HP) i many (MP).
Mana odnawia się bazowo w tempie 1 MP co 3 sekundy aktywnej gry.
Skrót można zmienić w sterowaniu. **F3** pokazuje podpowiedzi i diagnostykę.

Niebieski pierścień wokół numeru poziomu wypełnia się przeciwnie do ruchu wskazówek zegara co 100 XP. Zbieranie surowców,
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
Pod portretem widać tarczę z procentem ochrony i ikonami założonej zbroi.
Etykieta biomu znajduje się pod minimapą. Po wycelowaniu w blok u góry ekranu
pojawia się jego miniatura z nazwą i podpowiedzią o dostępnej akcji.
Pasek postępu wydobycia pojawia się pod celownikiem.

## Wyświetlanie

**Grafika → Obraz i wydajność**: wybierz okno, pełny ekran bez ramek (rozdzielczość
pulpitu) lub pełny ekran wyłączny (tryby monitora głównego lub wykrytego zastępczo).
Wybierz rozdzielczość przyciskami −/+ i kliknij **Zastosuj**. **Alt+Enter** przełącza
okno i pełny ekran bez ramek. Gdy zapisany tryb wyłączny jest niedostępny, gra
używa trybu bez ramek. W sekcji **Styl shaderów** wybierz Naturalny, Vibrant lub Filmowy;
osobno ustawisz chmury i bloom. Opcje są częścią wbudowanego renderera, nie zewnętrznym
pakietem shaderów. Dla słabszych komputerów wybierz Wydajność, wyłącz bloom i cienie
oraz ogranicz zasięg widoku.

## Ekwipunek

**E** otwiera plecak (27 pól) i pasek (9 pól). Po lewej są zakładki **Postać**, **Rozwój** (przetrwanie)
i **Warsztat**. Strzałki zmieniają strony: materiały, części, narzędzia proste,
narzędzia kamienne, ubrania, drewno i żelazo. W trybie kreatywnym dostępne są
trzy ostatnie strony bez kosztów. E lub Esc zamyka okno.
W grze widać animowaną rękę z wybranym blokiem, a w przetrwaniu także paski życia i many, poziom i pancerz.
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
- Kamień, piaskowiec i cegły wymagają kilofa, drewno, deski i rozbijanie skrzyni — siekiery.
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

## Sterowanie domyślne

| Klawisz | Działanie |
| --- | --- |
| F3 | FPS, średni i najdłuższy czas klatki z ostatniego okna 0,5 s, współrzędne chunka, siatki, instancje, zadania, kolejka i szacowany rozmiar geometrii |
| Wznów / Esc w pauzie | Powrót do gry i przejęcie myszy |
| WASD | Ruch (chód: 4,5 kratki/s) |
| Mysz | Rozglądanie |
| F | Włącz / wyłącz lot w trybie kreatywnym |
| Spacja | Skok lub wznoszenie |
| Ctrl (przytrzymaj) | Sprint (12 kratek/s) lub turbo w locie |
| Shift (przytrzymaj) | Kucanie (1,8 kratki/s) z ochroną krawędzi lub opadanie w locie |
| E | Postać i plecak |
| Q / Ctrl + Q | Wyrzuć przedmiot / cały stos |
| LPM / PPM | Usuwanie / stawianie bloku w zasięgu 6 jednostek |
| 1–9 / rolka | Wybór miejsca na pasku |
| Środkowy przycisk | Wybierz typ wskazanego bloku |
| Esc | Pauza i uwolnienie myszy |
| T | Włączenie / zatrzymanie powolnego ruchu słońca |
| Strzałki lewo / prawo | Ręczna zmiana położenia słońca |
| Zamknięcie okna | Wyjście |

## Zakres prototypu

- Teren z ziarna: równiny, doliny, skaliste grzbiety, polany i skupiska drzew o różnym pokroju.
- Chunki 16 × 16; promień widoku 2–24 chunki (domyślnie 8 przy braku ustawień).
  Mgła gęstnieje od 46% do 96% zasięgu. Renderer pomija odległe narożniki
  kwadratu, zachowując zapas na ruch w obrębie chunka. Kolory są pakowane
  do RGBA8, a indeksy do 16 bitów, jeśli pozwala na to liczba wierzchołków.
  Siatki powstają w tle (`AsyncComputeTaskPool`), zaczynając od najbliższych,
  i są współdzielone między kopiami tego samego fragmentu w pętli. Zadanie
  otrzymuje ziarno, parametry i zmiany w obszarze 18 × 18 (z marginesem na AO).
  Po edycji stara siatka pozostaje do podmiany; nieaktualne wyniki są odrzucane.
  F3 pokazuje osobno liczbę siatek i liczbę instancji w kadrze po odrzuceniu przez kamerę.
  Do cieni mogą być potrzebne również obiekty poza widokiem. F3 szacuje rozmiar atrybutów wierzchołków i indeksów unikalnych siatek,
  nie całkowite użycie RAM ani VRAM.
- Po edycji przebudowują się tylko dotknięte chunki i sąsiedzi na granicy.
- Kolizje prostopadłościanu gracza, grawitacja i skok, powrót po upadku poza mapę.
- Własna perspektywa ręki (63°) niezależna od FOV świata, ortograficzny podgląd postaci.
- Autorskie tekstury 32 × 32 Embervale. Z bliska pozostają ostre piksele,
  w oddali gra płynnie miesza pięć poziomów szczegółowości atlasu.
  W pełni oświetlone sąsiadujące ściany z tym samym kafelkiem łączą się
  w prostokąty do 4 × 4 bloków. Tekstura powtarza się co blok; narożniki
  z cieniowaniem zachowują indywidualne wierzchołki.
- Trawa: kolorowy wierzch i osobna nakładka boków; spód to ziemia.
- Drewno: osobne tekstury kory i przekroju; liście: maska alfa i ukośne gałązki na brzegach bliskich koron.
- Voxelowe ambient occlusion na narożnikach, również na granicach chunków.
- HDR, światło nieba i odbicie od gruntu liczone w shaderze, ciepłe światło niskiego słońca.
- **Lżejsze efekty** (domyślnie włączone także przy starszej konfiguracji): własne niebo
  (`shaders/sky.wgsl`) z chmurami i poświatą oraz sprzętowe filtrowanie cieni.
  Po wyłączeniu tej opcji gra używa atmosfery Bevy i filtrowania Gaussian.
  **Chmury** sterują kryciem w shaderze własnego nieba, a **Bloom** jest osobnym przełącznikiem
  (domyślnie wyłączonym). Jakość obrazu nadal niezależnie steruje MSAA i mapami cieni:
- **Wydajność** (domyślnie): bez MSAA, 2 kaskady cieni 1024.
  **Jakość**: MSAA ×4, 4 kaskady 2048. Zasięg cieni jest ograniczony
  zasięgiem terenu. W trybie wydajności wynosi do 72 bloków i maleje do około
  40 przy polu widzenia 100°. W trybie jakości sięga do 100 bloków.
- Na dalekich siatkach gra pomija naturalne kępy trawy, patyki i otoczaki.
  Boczne gałęzie łączy z koroną drzewa i pomija zacienienie narożników,
  aby łączyć więcej ścian. Zmiany gracza są zachowywane w obu trybach.
- W obu profilach teren korzysta z `assets/shaders/terrain.wgsl`. Shader liczy rozproszone oświetlenie
  jednego słońca i nieba bez przeglądania list lokalnych świateł. Zachowuje wycięcia
  roślinności, cieniowanie narożników, mgłę i cienie zgodne z ustawieniami.
- Mgła i poświata zaczynają się przy 78% dystansu widzenia. Przy 96% zasięgu
  mgła całkowicie ukrywa krawędzie ładowanego terenu.
  Przy ręcznej aktualizacji kopiuj razem program i cały katalog `assets`.
- Prosty HUD i celownik. Dno świata jest niezniszczalne.

Wysokość: 769 warstw od Y=−256 (niezniszczalne dno) do Y=512 włącznie.
Poziom morza wynosi Y = 0. Gra jest jednoosobowa.
Kod gry jest w Rust; sterownik Vulkan i zależności systemowego okna pozostają
natywnymi komponentami systemu operacyjnego.

## Zależności

Zapis: `serde` i `ron`, PNG: `image`. Silnik: `bevy`, z jawnie wybranymi funkcjami:
rendering 3D/PBR, zasoby, okno Wayland/X11, wejście, UI i wbudowana czcionka.
Włączono również `bevy_post_process` dla efektu bloom.
Nie włączono domyślnego zestawu funkcji, audio ani gamepadów.
Cargo pobiera także wymagane zależności pośrednie, w tym wgpu i bindingi Vulkan.
`Cargo.lock` utrwala rozwiązaną wersję całego zestawu zależności.

## Weryfikacja

Porównanie CPU: `cargo test --locked compare_sizes -- --ignored --nocapture`.
Oba rozmiary obejmują ten sam kwadrat 128 × 128, dla trzech ziaren i 12 przebiegów.
Czasy w µs dotyczą budowy całego obszaru i średniej z 48 edycji z przebudową
sąsiadów. Test sprawdza zgodność liczby wierzchołków. Nie mierzy GPU ani FPS.
Do pomiaru wydajności użyj `--release` zamiast porównywania różnych profili.

```sh
cargo fmt --check
cargo check --locked
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo run --locked -- --smoke-test
```

Podgląd paneli zbroi, biomu, wskazanego krzewu i zmiany przedmiotu można uruchomić
przez `cargo run --locked -- --smoke-test --fixed-view --hud-view`.

Tryb `--smoke-test` otwiera prawdziwe okno i kończy aplikację po 180
aktualizacjach plus oczekiwanie na siatki (do 1200 dodatkowych klatek).
`--fixed-view` ustawia stałą kamerę bez zrzutu. `--profile-render` włącza
diagnostykę przebiegów renderowania tylko podczas testu.
Do `--smoke-test --fixed-view` dodaj jeden z przełączników `--lake-view`,
`--meadow-view`, `--panorama-view`, `--map-view` lub `--dive-view`, aby obejrzeć biomy.
Test sprawdza inicjalizację aplikacji i renderera, ale nie zastępuje
ręcznego testowania sterowania i oceny obrazu. Backend i wybrany adapter są
wypisywane w logach startowych.

Zrzut okna podczas testu można zapisać poleceniem:

```sh
BLOCKCRAFT_SCREENSHOT=/tmp/blockcraft.png cargo run --locked -- --smoke-test
```

Zrzut wymusza stały widok i jest zlecany dopiero po pomiarze; test czeka wtedy
jeszcze 60 aktualizacji na zapis. Dla stałego widoku dodanie `--sun-view`
ustawia kamerę testową w stronę słońca, a `--grove-view` tworzy testowe drzewo i zbliżenie; zwykła gra nie zmienia swojej kamery.

### Układ zasobów

Zasoby są rozdzielone według przeznaczenia: `audio/music` zawiera muzykę,
`textures/blocks`, `textures/items`, `textures/characters`,
`textures/environment` i `textures/effects` przechowują tekstury,
`ui/menu` i `ui/hud` elementy interfejsu, a `shaders` pliki WGSL.
Katalogi `data` i `i18n` pozostają osobno. Przy dodawaniu assetu używaj
tej samej ścieżki w kodzie i w katalogu `assets`.

## Tekstury i słońce

### Podmiana grafiki bez kompilacji

Podmień PNG w `assets`, zachowaj nazwę i uruchom grę ponownie. Nie musisz
uruchamiać skryptów z `tools` – mogą nadpisać Twoje zmiany.

| Pliki względem `assets` | Co zmieniają |
| --- | --- |
| `ui/hud/crosshair.png` | Celownik wyświetlany na środku ekranu w rozmiarze 16 × 16 |
| `ui/hud/empty.png`, `ui/hud/full.png` | Panel HP, MP i XP. Oba obrazy muszą mieć 860 × 184 px. Edytuj je jako dwie warstwy: ten sam układ, różne wypełnienie. Zachowaj położenie pasków i pierścienia. Napisy i liczby dodaje gra. |
| `textures/characters/weave.png` | Faktura postaci (64 × 64). Jasny wzór jest mnożony przez kolory z kreatora. Lewy górny obszar 32 × 7 px zawiera fakturę slipów i stanika. Kroje obu sylwetek są odwzorowane bezpośrednio na powierzchni ciała. |
| `ui/menu/dusk.png`, `ui/menu/logo.png` i pozostałe PNG w `ui/menu` | Tło, logo i ikony przycisków |
| `textures/items/basic0.png`–`basic4.png`, `textures/items/stone0.png`–`stone4.png` | Ikony narzędzi prostych i kamiennych |
| `textures/items/wear0.png`–`wear11.png` | Ubrania i pancerze w atlasie |
| `textures/environment/clouds.png`, `textures/effects/cracks/crack0.png`–`crack5.png` | Chmury i kolejne etapy pękania bloku |

Skrypt `python3 tools/biomes.py` z biblioteką Pillow odtwarza 14 tekstur biomów
w katalogach `assets/textures/blocks` i `assets/textures/items`. Nadpisuje te pliki.
Wygląd wody określa `assets/shaders/water.wgsl`.

### Jak narysować i podmienić teksturę atlasu

1. Utwórz kwadrat 32 × 32 px w edytorze pixel art. Użyj ołówka bez wygładzania.
   Dopasuj przeciwne krawędzie, żeby materiał można było powtarzać.
2. Eksportuj do PNG RGB/RGBA, bez marginesów. Gra przyjmuje też kwadraty
   8–512 px, skaluje do 32 × 32 bez wygładzania. Zachowaj kopie oryginałów.
3. Podmień odpowiedni plik w `assets`:

| PNG | Zastosowanie |
| --- | --- |
| `textures/blocks/stone.png`, `textures/blocks/dirt.png`, `textures/blocks/planks.png`, `textures/blocks/bricks.png` | Pełny kolor na wszystkich ścianach kamienia, ziemi, desek i cegieł |
| `textures/blocks/grass_block_top.png` | Kolorowa góra trawy |
| `textures/blocks/grass_block_side.png` | Kolorowa baza boku; spód bloku korzysta z ziemi |
| `textures/blocks/grass_block_side_overlay.png` | Kolorowe źdźbła na przezroczystym tle |
| `textures/blocks/oak_log.png`, `textures/blocks/oak_log_top.png` | Kora oraz przekrój góra/dół |
| `textures/blocks/oak_sprigs.png` | Ażurowe gałązki; nasada na dole tekstury |
| `textures/blocks/birch_sprigs.png`, `textures/blocks/spruce_sprigs.png` | Wystające gałązki brzozy i świerku; nasada na dole tekstury |
| `textures/blocks/birch_leaves.png`, `textures/blocks/spruce_leaves.png` | Liście brzozy i igliwie świerku z przezroczystymi prześwitami |
| `textures/blocks/oak_leaves.png` | Kolorowe liście, alfa poniżej 128 tworzy otwory |
| `textures/blocks/chest.png`, `textures/items/rope.png`, `textures/blocks/stick.png`, `textures/blocks/pebble.png`, `textures/blocks/tuft.png` | Skrzynia, lina, patyk, kamyk i kępka trawy |
| `textures/items/pick_head.png`, `textures/items/axe_head.png`, `textures/items/spade_head.png`, `textures/items/sword_blade.png`, `textures/items/knife_blade.png` | Części narzędzi i broni |

4. Uruchom ponownie grę. Nie trzeba kompilować po zmianie PNG. Przy pierwszym
   starcie i po zmianie zawartości gra buduje `.cache/atlas.png` z obramowaniem
   po 8 px. Nie edytuj atlasu ręcznie. Aby wymusić odbudowę, usuń `.cache/atlas.key`.
   Brakujące lub błędne grafiki zastępuje szachownica (nakładkę – przezroczystość).

Nowy rodzaj bloku wymaga kodu: dodaj `Tile` i nazwę w `FILES` w `src/textures.rs`
(w tej samej kolejności, nakładka ostatnia, zaktualizuj `COUNT`), `Block`, `ALL`,
`name` i `tile` w `src/world.rs`, skrót w `src/game.rs` oraz źródło surowca.
Zmiana długości plecaka wymaga zmiany wersji zapisu. Ikony bloków powstają
automatycznie z tekstur atlasu, więc nie trzeba podmieniać ich osobno.

Słońce to dysk renderowany przez shader nieba lub model atmosfery, powiązany z tym samym światłem
kierunkowym, które oświetla teren. Nie jest obiektem z kolizją ani symulacją
astronomiczną. Dysk jest celowo powiększony do testów, ekspozycja jest rozjaśniona
dla czytelności tekstur. Ruch obejmuje tylko dzień i zatrzymuje się przed horyzontem;
nie ma jeszcze nocy, księżyca ani gwiazd.

Tekstury bloków, znalezisk, liny i głowic oraz sześć faz pękania
można odtworzyć poleceniami `python3 tools/art.py` i następnie `python3 tools/woodland.py` (wymaga Pillow, nadpisuje te PNG).
Wygładzone ikony interfejsu generuje osobno `python3 tools/ui_icons.py`.
Narzędzia, kamienne części, otoczak i patyk odtwarza `python3 tools/field_items.py` (uruchom na końcu).
Patyk zajmuje pełne 32 × 32 piksele bloku. Obrót o wielokrotność 90° jest stały dla danego
miejsca i dotyczy także maski celowania. Kępa trawy zajmuje nadal 32 × 19 pikseli. Otoczak próbkuje kamień w skali 32 pikseli na blok,
z pionowymi bokami i kwadratową podstawą. Do gry wystarczą gotowe grafiki, bez Pythona.
