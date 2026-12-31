# Zasoby Embervale

## Układ zasobów

Ścieżki ładowane przez Bevy są względne wobec `assets/`.

- `audio/music/ember.mp3` gra w pętli w menu i milknie po wejściu do świata.
- `textures/` zawiera tekstury bloków, przedmiotów, postaci, otoczenia i efektów.
- `ui/menu/` i `ui/hud/` zawierają elementy interfejsu. Licencja fontu Lato
  znajduje się w `ui/menu/Lato-license.txt`.
- `shaders/` zawiera [shadery WGSL](graphics.md).
- `data/` przechowuje [definicje gry](game-data.md), a `i18n/` katalogi PL i EN.

## Rozdzielczość tekstur

| Katalog w `assets/textures` | Rozmiar | Zastosowanie |
|---|---|---|
| `blocks/` | 32 × 32 px | Ściany bloków i roślinność w świecie |
| `items/` | 64 × 64 px | Ikony, modele narzędzi, części, odzież, żywność |
| `characters/` | 64 × 64 px | Wzór postaci i ubrań |
| `mobs/` | 64 × 64 px | Wzór widma w `wisp.png`, nakładany na każdą ścianę modelu i barwiony kolorem bryły |

Ikony bloków powstają w 64 × 64 px z widocznych ścian 32 × 32 px.
Dla zbieranych roślin, patyka i otoczaka można dodać osobny PNG w `items/`
pod taką samą nazwą jak w `blocks/`. Przykładowo `items/stick.png` zmienia
patyk w plecaku, dłoni i jako upuszczony przedmiot. Bez tego pliku gra używa
grafiki z atlasu. Maska celowania w świecie zawsze korzysta z wariantu bloku.

Narzędzia korzystają z jednego obrazu dla ikony i bryły 3D. Piksele o alfie
co najmniej 128 tworzą bryłę. Rozmiar modelu i punkt chwytu są stałe.
Chmury, efekty i elementy UI zachowują własne rozmiary.

Podgląd w osobnych katalogach testowych wykonasz poleceniem
`python3 tools/dev.py smoke hud item portrait wisp --shot`.

## Modele postaci

Każdy PNG w `assets/textures/characters/` ma 64 × 64 px. W pozycji bazowej
**jeden blok świata odpowiada 64 pikselom w każdej osi**. Blok ma 16 jednostek
modelu, a jedna jednostka ma 4 piksele. Przód głowy o wymiarach 8 × 8 jednostek
zajmuje 32 × 32 px. Bok tej samej głowy zajmuje 28 × 32 px.

Przy zmianie wyglądu lub ubioru gra łączy maski, uśrednia kolory do wymiarów
ścian i pakuje wzory do wspólnego atlasu. Identyczne ściany współdzielą wzór.
Przy powiększeniu widać ostre piksele. Góra obrazu odpowiada górze pionowej
ściany. Biel zachowuje kolor z kreatora, a szarość go przyciemnia.
Kształty i wymiary części ciała definiują `src/avatar.rs` i `src/avatar/head.rs`.

| Plik lub przedrostek | Zastosowanie |
|---|---|
| `skin.png`, `hair.png` | Faktura skóry i włosów, również brody |
| `locks_0.png`–`locks_6.png` | Pasma dla siedmiu fryzur w kolejności z kreatora |
| `fringe_0.png`–`fringe_6.png` | Kontury grzywek w kolejności z kreatora |
| `ear.png`, `ear_elf.png` | Kontury uszu zwykłych i spiczastych, od nasady po lewej do czubka po prawej |
| `eyes_*`, `iris_*`, `lashes_*`, `shine_*`, `brows_*` | Białka, tęczówki, powieki ze źrenicami, refleksy i brwi. Numery 0–3 odpowiadają kształtom oczu. |
| `mouth_0.png`–`mouth_3.png`, `teeth.png` | Uśmiech, usta neutralne, szeroki uśmiech i półuśmiech. Zęby są widoczne w wariancie 2. |
| `nose.png`, `cheeks.png` | Cień nosa i rumieńce |
| `freckles.png`, `scar.png`, `paint.png`, `glasses.png` | Piegi, blizna, malowanie i okulary |
| `cloth_*` | Czapka, tunika, spodnie i obuwie |
| `wood_*`, `iron_*` | Drewniany i żelazny pancerz |
| `sleeve.png` | Rękawy tuniki |
| `briefs_m_*`, `briefs_f_*`, `top_*` | Krój bielizny. Końcówki `front`, `back` i `side` oznaczają przód, tył i boki. |
| `linen.png`, `weave.png` | Splot i kolor bielizny. Barwnik pochodzi z kolumny 16 w wierszu 4 pliku `weave.png`, licząc od zera. |

Maski zapisz jako PNG RGBA. Przezroczyste piksele odsłaniają warstwę pod spodem.
Połowiczna przezroczystość pozwala wygładzić kontur. Na plikach twarzy rysuj
obie strony na jednym kwadracie 64 × 64 px, z początkiem w lewym górnym rogu.
Środki oczu leżą około (17, 36) i (47, 36), a usta około (32, 54).
Kolor tęczówki pochodzi z palety oczu. Brwi korzystają z przyciemnionego
koloru włosów, usta i wnętrza uszu z odcienia skóry. Malowanie korzysta z barwnika
tuniki. Wariant naturalny mrocznych elfów korzysta z barwy oczu.
Dla grzywek i uszu gra odczytuje kontur z kanału alfa. W każdej kolumnie
buduje bryłę od pierwszego do ostatniego piksela o wartości alfa co najmniej 128.

Dla ubrań i zbroi w miejsce gwiazdki wpisz `head`, `chest`, `legs` lub `feet` i dodaj
rozszerzenie `.png`. Przykładowo `iron_chest.png` pokrywa napierśnik,
naramienniki i osłony przedramion. Klamry i ćwieki mają własne kolory.
Portret HUD-u korzysta z tych samych wzorów głowy co model 3D.
Przy zmianie stroju sprawdź też osobną ikonę `textures/items/wear*.png`.

Do kontroli wyglądu użyj `python3 tools/dev.py smoke editor features outfit armor body crouch hud --shot`.
Polecenie `python3 tools/dev.py smoke reskin --shot` zmienia postać na elfa
bez stroju po załadowaniu pierwszego modelu. Porównaj twarz modelu 3D z portretem
w edytorze i sprawdź, czy na tułowiu nie pojawiły się fragmenty innych tekstur.
Scena `rear` pokazuje ten sam model od tyłu. Wycięcia slipów wyznaczają maski
`briefs_*`. Tył slipów wystaje maksymalnie o jeden piksel modelu.
Generatory `tools/characters.py` i `tools/features.py` odtwarzają wzory poza ręcznie przygotowanym plikiem `weave.png`.

## Podmiana grafiki bez kompilacji

Podmień PNG w `assets`, zachowaj nazwę i uruchom grę ponownie. Nie musisz
uruchamiać skryptów z `tools` – mogą nadpisać Twoje zmiany.

| Pliki względem `assets` | Co zmieniają |
| --- | --- |
| `ui/hud/crosshair.png` | Celownik wyświetlany na środku ekranu w rozmiarze 16 × 16 |
| `ui/hud/heart.png`, `crystal.png`, `bolt.png` | Ikony HP, MP i energii. Paski, portret i napisy powstają w `src/vitals.rs`. |
| `ui/hud/shield.png`, `ui/hud/lake.png`, `ui/hud/legacy.png` i pozostałe ikony biomów | Ochrona postaci, bieżący biom i symbol dawnego generatora |
| `ui/hud/sigil0.png`–`sigil3.png`, `wheel0.png`–`wheel4.png`, `medallion.png` | Symbole zaklęć, koło wyboru i medalion |
| `textures/characters/*.png` | [Tekstury modeli postaci](#modele-postaci) |
| `ui/menu/dusk.png`, `ui/menu/logo.png` i pozostałe PNG w `ui/menu` | Tło, logo i ikony przycisków |
| `textures/items/basic0.png`–`basic4.png`, `textures/items/stone0.png`–`stone4.png` | Ikony narzędzi prostych i kamiennych |
| `textures/items/wear0.png`–`wear11.png` | Ikony ubrań i pancerzy w plecaku |
| `textures/environment/clouds.png`, `textures/effects/cracks/crack0.png`–`crack5.png` | Chmury i kolejne etapy pękania bloku |

## Jak narysować i podmienić teksturę atlasu

1. Utwórz kwadrat o rozmiarze z tabeli w edytorze pixel art. Użyj ołówka bez wygładzania.
   Dopasuj przeciwne krawędzie, żeby materiał można było powtarzać.
2. Eksportuj do PNG RGB/RGBA, bez marginesów. Gra przyjmuje też kwadraty
   8–512 px i skaluje je do rozmiaru z tabeli bez wygładzania. Zachowaj kopie oryginałów.
3. Podmień odpowiedni plik w `assets` zgodnie z tabelą.

| PNG | Zastosowanie |
| --- | --- |
| `textures/blocks/sand.png`, `sandstone.png`, `snow.png` | Podłoże plaż, dna i szczytów |
| `textures/blocks/poppy.png`, `cornflower.png`, `daisy.png`, `reed.png`, `fern.png`, `mushroom.png` | Kwiaty, trzciny, paprocie i grzyby |
| `textures/blocks/bush.png`, `blueberry_bush.png`, `raspberry_bush.png` | Pusty krzew i krzewy z owocami |
| `textures/items/raw_meat.png`, `hide.png`, `bone.png`, `fur.png`, `tusk.png`, `horn.png` | Łupy ze ssaków, generowane przez `tools/items.py` |
| `textures/items/raw_fish.png`, `scales.png` | Ryby i łuski |
| `textures/items/blueberry.png`, `raspberry.png` | Owoce |
| `textures/blocks/waterweed.png`, `heather.png`, `edelweiss.png` | Roślina wodna, wrzos i szarotka |
| `textures/blocks/granite.png`, `basalt.png`, `limestone.png`, `slate.png` | Skały i ich ikony w plecaku |
| `textures/mobs/fur.png` | Wspólny wzór sierści 64 × 64 px. Kolory i pozy gatunków określa `src/avatar/wildlife.rs` |
| `textures/blocks/stone.png`, `textures/blocks/dirt.png`, `textures/blocks/planks.png`, `textures/blocks/bricks.png` | Pełny kolor na wszystkich ścianach kamienia, ziemi, desek i cegieł |
| `textures/blocks/grass_block_top.png` | Kolorowa góra trawy |
| `textures/blocks/grass_block_side.png` | Kolorowa baza boku. Spód bloku korzysta z ziemi |
| `textures/blocks/grass_block_side_overlay.png` | Kolorowe źdźbła na przezroczystym tle |
| `textures/blocks/oak_log.png`, `textures/blocks/oak_log_top.png` | Kora oraz przekrój góra/dół |
| `textures/blocks/oak_sprigs.png` | Ażurowe gałązki. Nasada na dole tekstury |
| `textures/blocks/birch_sprigs.png`, `textures/blocks/spruce_sprigs.png` | Wystające gałązki brzozy i świerku. Nasada na dole tekstury |
| `textures/blocks/birch_leaves.png`, `textures/blocks/spruce_leaves.png` | Liście brzozy i igliwie świerku z przezroczystymi prześwitami |
| `textures/blocks/oak_leaves.png` | Kolorowe liście, alfa poniżej 128 tworzy otwory |
| `textures/blocks/chest.png`, `textures/items/rope.png`, `textures/blocks/stick.png`, `textures/blocks/pebble.png`, `textures/blocks/tuft.png` | Skrzynia, lina, patyk, kamyk i kępka trawy |
| `textures/items/pick_head.png`, `textures/items/axe_head.png`, `textures/items/spade_head.png`, `textures/items/sword_blade.png`, `textures/items/knife_blade.png` | Części narzędzi i broni |

4. Uruchom ponownie grę. Nie trzeba kompilować po zmianie PNG. Przy pierwszym
   starcie i po zmianie zawartości gra buduje `.cache/atlas.png` z obramowaniem
   po 8 px. Nie edytuj atlasu ręcznie. Aby wymusić odbudowę, usuń `.cache/atlas.key`.
   Brakujące lub błędne grafiki zastępuje szachownica (nakładkę – przezroczystość).

## Dodanie bloku

Dodaj `Tile` i ścieżkę bez rozszerzenia w `FILES` w `src/textures.rs`
(w tej samej kolejności, nakładka ostatnia, zaktualizuj `COUNT`), `Block`, `ALL`,
`name_key` i `tile` w `src/world.rs`, klucze PL i EN oraz źródło surowca.
Atlas ma 9 kolumn i 8 rzędów po 144 px na kafelek. W `assets/shaders/terrain_depth.wgsl`
tylko pierwsze sześć kafelków pierwszego rzędu pomija próbkowanie alfa
(`u < 6/9` i `v < 1/8`).
Po zmianie ich kolejności lub liczby sprawdź próg i uruchom
`cargo test --locked textures`. Ikony bloków powstają
automatycznie z tekstur atlasu, więc nie trzeba podmieniać ich osobno.

Patyk zajmuje pełne 32 × 32 piksele bloku. Obrót o wielokrotność 90° jest stały dla danego
miejsca i dotyczy także maski celowania. Kępa trawy zajmuje nadal 32 × 19 pikseli. Otoczak próbkuje kamień w skali 32 pikseli na blok,
z pionowymi bokami i kwadratową podstawą.

## Generatory

Uruchom `python3 tools/generate.py all` w katalogu projektu. Skrypt tworzy
podgląd w `target/generated-*` i porównuje piksele z bieżącymi obrazami.
Grupy `textures`, `biomes`, `ui` i `logo` można sprawdzić osobno.
`python3 tools/generate.py biomes` tworzy tekstury podłoża, skał, roślin, owoców i sierści.
Za wodę odpowiada [shader](graphics.md). Wersje skryptowe
części tekstur i logo różnią się od tych w grze. Przed użyciem `--apply`
przejrzyj listę różnic. [Instalacja Pillow i kolejność generatorów](../CONTRIBUTING.md).
