# Pomiary wydajności

Komendy uruchamiaj w głównym katalogu projektu. Poniższe dwa polecenia
obejmują pomiary CPU i typowe sceny do sprawdzenia renderera.

```sh
python3 tools/dev.py bench
python3 tools/dev.py smoke fixed grove sun lantern stream --release
```

`bench` uruchamia testy odczytów świata i budowy siatek w jednym wątku, w profilu release.
Wypisuje mediany czasu odczytów i budowy siatek 16 × 16 dla każdego ziarna.
Pełne dane, w tym wyniki dla 32 × 32, zapisuje w `target/bench.log`.
Przed następnym pomiarem skopiuj ten plik, jeśli chcesz go zachować.
`smoke` otwiera okno dla każdej sceny i zapisuje osobne logi w `target/smoke/`.
Okno testowe utrzymuje ciągłą pracę po utracie fokusu. W zwykłej grze
aktywna symulacja w tle odświeża się co około 33 ms, a bezczynne menu
lub lokalna pauza bez obsługi LAN co 125 ms.
Przed porównaniem sprawdź wersję generatora, ziarna i liczbę wierzchołków.
Do pomiaru maksymalnej wydajności wyłącz w ustawieniach testowych limit FPS
i synchronizację pionową. Zanotuj rozdzielczość, pole widzenia i profil jakości.
Historyczne wyniki poniżej dotyczą starszych wersji gry.

## Pomiar obciążenia w grze

`performance.rs` mierzy czas od początku pracy aplikacji w `First` po
ograniczniku klatek do `Last`. Jest to czas ścienny systemów głównych.
Nie obejmuje wszystkich wątków renderowania i nie określa procentowego
użycia procesora. Na urządzeniach udostępniających znaczniki czasu wgpu
`performance/gpu.rs` co około 110 ms wstawia parę znaczników wokół
`CameraDriverLabel` i asynchronicznie odczytuje 16 bajtów. Przy zajętym
buforze następna próbka czeka. CPU i GPU pracują równolegle, więc ich
czasy mogą się pokrywać. Pomiar GPU obejmuje kamery i ich przebiegi,
bez oczekiwania na synchronizację okna.

Do porównań przy tej samej jakości używaj pliku RON z `adaptive:false` i
parametru `--graphics`. W przeciwnym razie sprawdź w logu `Frame balance`
oraz poziom redukcji. Porównuj te same sceny i zanotuj, czy gra budowała
[pamięć podręczną tekstur](zasoby.md). Każdy katalog `smoke` jest nowy.
W trakcie gry Bevy rozdziela generowanie siatek i poziomów szczegółowości
atlasu między wątki. Zmiana pozycji kamery lub geometrii unieważnia
zapamiętane cztery projekcje zasłonięcia. Sam obrót kamery ich nie zmienia.

## Pomiar ruchu gracza

`cargo test --locked --release movement_benchmark -- --ignored --nocapture --test-threads=1`
uruchamia siedem serii po 10 000 klatek ruchu po przekątnej na płaskiej podłodze.
Każda klatka symuluje 16 ms. Co 20 klatek gracz wraca na początek odcinka.
Porównuj medianę z wierszy `movement_us`. Wynik w mikrosekundach obejmuje
wykonanie harmonogramu Bevy z systemem ruchu. Pomiar odbywa się bez renderowania.

## Fauna i profil terenu

`cargo test --locked --release wildlife_benchmark -- --ignored --nocapture --test-threads=1`
mierzy symulację fauny i obliczanie póz w miejscu startu, pod wodą oraz
w Uroczysku na ziarnie 0. Dla każdej pozycji kamery porównuj liczbę zwierząt
i medianę czasu kroku z ośmiu serii po 1000 kroków. W grze symulacja działa
10 razy na sekundę. Pomiar pomija renderowanie i przesyłanie danych do GPU.

Do sprawdzenia rzeźby terenu służą dwa testy z wydrukiem wyników.
`cargo test --locked mountain_ranges -- --nocapture` próbkuje kolumny co 9 pól
na czterech ziarnach. Liczy lokalne różnice wysokości i szuka szczytów.
Pomiar obejmuje osobno zbocza od 112 bloków wzwyż oraz głębokość oceanów.
`cargo test --locked terrain_beyond_the_start -- --nocapture` sprawdza na
pięciu ziarnach trawiaste działki 11 × 11 oddalone o co najmniej 128 pól od
startu. Dopuszcza różnicę dwóch bloków między najwyższym a najniższym
punktem działki, pomija drzewa i inne obiekty na gruncie.

Polecenie `cargo test --locked world::caves -- --nocapture` sprawdza
przecięcia tuneli, prześwit nad skałą macierzystą i przykładową drogę
na dno. Na domyślnej mapie z ziarnem 0 test rozpoczyna się przy
(178, 6, −383). Szuka sąsiednich pól z dwoma wolnymi blokami nad podłożem
i różnicą wysokości co najwyżej jednej kratki. To test geometrii przejścia.
Widoki wejścia, dna, szczytu i polany można porównać poleceniem
`python3 tools/dev.py smoke cave bedrock ranges panorama --shot`.

## Pomiar odczytów świata

`cargo test --locked --release local_read_benchmark -- --ignored --nocapture`
wykonuje pięć serii po 320 000 odczytów. Wiersze `local_reads` zawierają liczbę
niepustych bloków i czas w mikrosekundach. Porównuj mediany przy takim samym wyniku,
bez równoległej kompilacji. To pomiar CPU, nie FPS. Pamięć podręczna dotyczy
wyłącznie naturalnych kolumn; zmiany gracza zawsze mają pierwszeństwo.

## Pomiar siatek terenu

`cargo test --locked --release compare_sizes -- --ignored --nocapture`
porównuje ten sam obszar 128 × 128 dla trzech ziaren i dwóch rozmiarów chunka.
Porównuj mediany `full16_us` i `edit16_us` dla używanego w grze rozmiaru 16.
Liczba wierzchołków nie obejmuje indeksów ani pamięci atlasu. FPS sprawdzaj
osobno, z tym samym widokiem, rozdzielczością, profilem i zasięgiem cieni.

### Porównanie cache terenu (27.12.2026)

Punkt odniesienia: `9520ec6` (po scaleniu `main`, przed zmniejszeniem cache).
Na jednej maszynie uruchomiono gotowe binaria testowe release w kolejności
A–B–B–A, cztery razy, z filtrami `compare_sizes local_read_benchmark` oraz
`--ignored --nocapture --test-threads=1`. Mediany w µs:

| Pomiar CPU | Próbek na wersję | Przed | Po |
| --- | ---: | ---: | ---: |
| Siatki 128 × 128, chunk 16 | 96 | 9856,5 | 9684,5 |
| Przebudowa po edycji, chunk 16 | 96 | 192 | 187 |
| 320 000 odczytów | 40 | 5236,5 | 5150,5 |

Obie wersje: 181 848, 156 756 i 118 248 wierzchołków dla ziaren 123, 456 i 789;
166 300 niepustych odczytów. Różnice czasów są małe i nie mierzą zmiany FPS.

### Maski cieniowania i ponowne użycie tablicy ścian (27.12.2026)

Punkt odniesienia: `287403a`. Ponownie zmierzono obie wersje release na tej
samej maszynie, bez równoległej kompilacji. Cztery serie A–B–B–A testu
`compare_sizes --ignored --nocapture --test-threads=1` dały po 96 próbek na
wersję. Mediany dla chunków 16 × 16 używanych w grze:

| Pomiar CPU | Przed (µs) | Po (µs) | Skrócenie czasu |
| --- | ---: | ---: | ---: |
| Siatki obszaru 128 × 128 | 10 777,5 | 7 973,5 | 26,0% |
| Przebudowa po edycji | 209 | 156 | 25,4% |

To czasy budowania siatek, nie FPS ani czas ładowania całego świata. Porównuj
wersje w obrębie jednej serii, bo czasy bazowe różnią się między sesjami.
Przy 385 warstwach maska zajmowała 56 bajtów na kolumnę (18 × 18 kolumn na chunk).
Wątek zachowuje tablicę wyszukiwania ścian i czyści tylko użyte wpisy.

## Lot i doczytywanie terenu

Od v15 zakres Y to −256…512 włącznie. Maska AO ma 13 słów po 64 bity,
czyli 104 bajty na kolumnę, 33 696 bajtów na budowaną siatkę 16 × 16 z marginesem.
Nie jest przechowywana w gotowych siatkach. Porównuj `compare_sizes` w obrębie
jednej sesji, zwłaszcza po zmianie wysokości świata.

27.12.2026: `4cf301d` (385 warstw) i v15 z cache narożników szumu (769 warstw),
trzy serie A–B–B–A w release, po 72 próbki. Mediana `full16_us` spadła
z 8190,5 do 7036 µs, a `edit16_us` ze 158 do 139 µs. Liczby wierzchołków
dla trzech ziaren pozostały takie same. Pomiar nie obejmuje renderowania.

```sh
python3 tools/dev.py smoke stream --release
```

Po rozgrzewce kamera na Y=48 leci w stronę −Z o jeden blok na każdą ze 120
klatek. Trasa ma stałą długość, a nie stałą prędkość w sekundach. Sprawdź
`Stream` (najwięcej brakujących lub nieaktualnych siatek oraz zaległość na końcu),
`Frame ms` (w tym p99) i `Over 90 FPS budget` (odstępy ponad 11,11 ms).
W jednym procesie używaj tylko jednego widoku. Skrypt uruchamia sceny po kolei.

F3 pokazuje gotowe siatki oczekujące na przekazanie do Bevy oraz rozmiar danych
przekazanych w próbkowanej klatce, nie transfer zmierzony na GPU. Po klatce
dłuższej niż 16,67 ms budżet wynosi 1 MiB, poniżej 11,11 ms wynosi 2 MiB,
w pozostałych przypadkach 1,5 MiB. Budżet obejmuje geometrię terenu i wody. Pierwsza siatka zawsze może przekroczyć
limit. Pierwsze ładowanie i ekran ładowania nie ograniczają bajtów.
Pula zadań asynchronicznych dostaje 45% wątków logicznych, maksymalnie 16.
Gra przydziela do dwóch wątków do operacji wejścia i wyjścia, a pozostałe
przeznacza na systemy Bevy. Każda pula liczy przynajmniej jeden wątek.
Zadania i oczekujące wyniki zajmują łącznie po 12 miejsc na wątek roboczy
podczas ładowania (do 128) i po dwa w czasie gry (do 24).
Kierunek widoku rozstrzyga remisy odległości.

Wierzchołek terenu zajmuje 24 bajty (pozycja 3 × f32, normalna Snorm8x4,
kolor Unorm8x4, UV Unorm16x2). Głębokie podziemia poniżej Y = −68 mają
osobną siatkę. Nie rzucają cieni słonecznych. Każdy wątek zachowuje
ograniczoną pamięć podręczną wysokości i szumu. Przy tworzeniu całej
minimapy wątki dzielą między siebie wiersze. Po zmianie bloku wystarczy
odświeżyć jego kolumnę i sąsiednie pola korzystające z niej przy cieniowaniu.

Pomiary i sceny testowe używają generatora bieżącej wersji.
Zestawiaj wyniki z tym samym ziarnem i tym samym generatorem.
W logu `First complete mesh set` podaje czas do ukończenia pierwszego kompletu
siatek i liczbę wątków puli zadań asynchronicznych.

## Pomiar renderowania

Widoki `display world shadows sky` pokazują zakładki grafiki. `fullscreen`
wywołuje dwukrotnie F11 i sprawdza tryb oraz rozmiar okna w systemie.
Polecenie `python3 tools/dev.py smoke spring summer autumn winter --shot`
pokazuje brzeg tego samego jeziora w czterech porach roku. Zmiana dnia
podmienia parametry materiału roślinności bez przebudowy siatek terenu.

Sceny `clouds mist above valley` pokazują warstwę chmur z różnych wysokości.
Do sprawdzania napisów i mniejszych okien można wybrać `--language pl` lub
`--language en`, np. `python3 tools/dev.py smoke map hearth display --language en --shot`.
Język tej sesji i kopia ustawień graficznych trafiają do katalogu testu.

Do porównań z własnymi ustawieniami użyj kopii `graphics.ron`. Jeśli nie masz
takiego pliku, pomiń opcję `--graphics graphics.ron`, aby użyć domyślnych ustawień.

```sh
python3 tools/dev.py smoke fixed grove --release --graphics graphics.ron --shot
```

Skrypt kopiuje podany plik do katalogu danych każdej sceny. Parametr `--shot`
ustawia `BLOCKCRAFT_SCREENSHOT` na `view.png` obok `run.log`. Gra wykonuje
180 aktualizacji i w razie potrzeby czeka do 1200 dodatkowych klatek na siatki.
Zrzut jest zlecany po pomiarze. Gra zostaje wtedy otwarta na kolejne 60 aktualizacji.

Sprawdź, czy obie liczby w `meshes` są równe i czy nie ma błędów kompilacji WGSL. Porównuj naprzemiennie obie wersje
z tym samym profilem. `Frame ms` podaje medianę, p95, p99 i maksimum ze 120 odstępów
między aktualizacjami, a nie czas pracy samego GPU. `Over 60 FPS budget` liczy
odstępy dłuższe niż 1000/60 ms. Nie mierzy czasu prezentacji na monitorze.
`Mesh buffers` to suma bajtów wierzchołków i indeksów unikalnych siatek, nie VRAM.
Przy testach LOD sprawdzaj obie strony szwu. Najbliższa kopia
decyduje o szczegółach. Progi przy zbliżaniu i oddalaniu to odpowiednio
3 i 4 chunki w profilu Wydajność oraz 4 i 6 w profilu Jakość.
Przełączenie profilu zmienia plan siatek także bez poruszania kamerą.
Atlas musi zachować podzielność szerokości pojedynczego pola przez 16 (pięć poziomów).
Po dodaniu lokalnych świateł, sond, innej mgły lub zmianie parametrów materiału
sprawdź też założenia shadera `assets/shaders/terrain.wgsl` względem `StandardMaterial`.
`assets/shaders/terrain_depth.wgsl` obsługuje przebieg głębi i cienie chunków. Zakłada
białą bazę, nieprzekształcone UV atlasu i próg alfa 0,5 jak w przebiegu koloru.
Po zmianie materiału lub dodaniu prepassu normalnych albo wektorów ruchu
zaktualizuj również ten shader. Porównaj cienie gałązek w scenie `grove`
oraz krajobraz w scenie `fixed` dla obu wartości `light_fx` z włączonymi cieniami.

Dodaj `--profiler` do `python3 tools/dev.py smoke fixed --release`, aby zebrać diagnostykę przebiegów Bevy
(`elapsed_cpu`, a na obsługiwanym GPU również `elapsed_gpu`, w ms). Nie sumuj
nakładających się przebiegów. Do porównania FPS wyłącz profiler. `camera chunks`
liczy instancje terenu z listy `VisibleEntities` głównej kamery, nie wywołania GPU.

Do porównań biomów uruchom `python3 tools/dev.py smoke meadow lake ocean panorama dive ranges cliffs --release`.
`python3 tools/dev.py smoke ranges cliffs hollow --release --shot` pokazuje
śnieżny grzbiet, naturalną ścianę skalną i uroczysko z działającą symulacją fauny.
Sceny `wildlife` i `shoal` ustawiają modele do oględzin. Rozmieszczenie gatunków
w świecie sprawdzają testy `cargo test --locked life::wildlife`.
Porównuj te same sceny i ustawienia. Widok `stream` służy do sprawdzania zaległości
podczas ruchu. Sukces procesu oznacza zakończenie testu, a liczbę brakujących
siatek odczytasz z wiersza `Stream`.

### Nowy generator i fauna (30.12.2026)

Intel Core i5-14400, Intel Graphics (RPL-S), Vulkan, release bez profilera.
Sceny na ziarnie 0, po 120 odstępów między klatkami, 1280 × 720, FOV 45°,
zasięg 8 chunków, cienie włączone, VSync i limit FPS wyłączone. Tabela podaje
medianę i p95 w ms. W pierwszej serii włączono `light_fx`, w drugiej wyłączono.
Pomiary pokazują koszt całych konfiguracji. Każda scena miała po jednym
przebiegu w danej konfiguracji.

| Scena | Wydajność, mediana | Wydajność, p95 | Jakość, mediana | Jakość, p95 |
| --- | ---: | ---: | ---: | ---: |
| `ranges` | 4,56 | 8,78 | 7,60 | 11,51 |
| `cliffs` | 9,12 | 17,40 | 16,39 | 27,03 |
| `hollow` | 10,92 | 15,87 | 21,67 | 32,37 |
| `lake` | 11,05 | 16,25 | 26,44 | 42,80 |
| `dive` | 9,30 | 19,15 | 25,88 | 44,49 |
| `fixed` | 8,02 | 11,87 | 23,47 | 34,01 |
| `grove` | 12,77 | 34,39 | 24,25 | 38,86 |
| `stream` | 13,16 | 21,73 | 24,32 | 39,33 |

W trakcie lotu na 120 bloków kolejka brakujących siatek sięgała 32 na profilu
Wydajność i 37 na profilu Jakość. Na końcu trasy w obu przypadkach wynosiła zero.

W osobnym pomiarze CPU mediana kroku fauny wyniosła 2,95 µs w miejscu startu,
3,29 µs pod wodą i 4,52 µs w uroczysku. Na końcu serii w pobliżu kamery było
odpowiednio 15, 22 i 16 zwierząt. Test `bench` dał dla ziaren 123, 456 i 789
odpowiednio 32,37, 23,04 i 19,62 ms na siatki obszaru 128 × 128 z chunkami
16 × 16. Zmiana rzeźby terenu i roślinności zmieniła też liczbę wierzchołków.

### Historyczne pomiary renderowania (26.12.2026)

Wyniki z sześciu logów zapisanych w commicie `44c461c`. Program działał w release
z włączonym profilerem na Intel Graphics (RPL-S), Vulkan. Każdy pomiar obejmował
120 odstępów po przygotowaniu 257 z 257 siatek.

| Scena | Mediana (ms) | p95 (ms) | FPS |
| --- | ---: | ---: | ---: |
| fixed 1 | 10,31 | 11,27 | 96,67 |
| fixed 2 | 10,35 | 11,70 | 96,43 |
| fixed 3 | 10,76 | 14,17 | 89,36 |
| grove | 16,55 | 17,01 | 67,83 |
| lantern | 10,19 | 11,38 | 97,52 |
| sun | 8,01 | 13,49 | 125,72 |
