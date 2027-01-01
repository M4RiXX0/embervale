# Wbudowane shadery i ustawienia grafiki

Embervale korzysta z własnych rozszerzeń materiałów Bevy i shaderów WGSL. Nie wymaga
zewnętrznych shader packów. Ustawienia grafiki zapisują wybrany wygląd, a parametry
materiałów uwzględniają zatwierdzone ustawienia oraz bieżący poziom obciążenia.

## Ekran

Wybierz **Okno** lub **Pełny ekran**. **F11** i **Alt + Enter** przełączają
tryb od razu, również z poziomu menu. Gra używa systemowego pełnego ekranu
w rozdzielczości pulpitu na bieżącym monitorze. Rozmiar okna zmienisz
przyciskami −/+ lub przeciągając jego krawędź. Po powrocie z pełnego ekranu
gra przywraca poprzedni rozmiar obszaru gry.

**Ruch kamery** (`motion_percent`, 0–100%) reguluje kołysanie w rytmie
kroków, obniżenie przy lądowaniu i odrzut po trafieniu. Wartość 0 pozwala
zachować nieruchomą kamerę. Animacje postaci i sygnały otrzymanych obrażeń
pozostają widoczne. Celowanie i kolizje korzystają z pozycji fizycznej postaci.

**Skala HUD** zmienia rozmiar pasków, celownika, napisów nad zwierzętami
i elementów mapy. Zakres w menu wynosi 70–160% (`hud_percent`, domyślnie
100%). Jeśli okno jest zbyt małe na wybraną skalę, gra zmniejsza interfejs
na czas gry w tym oknie. Menu i ekwipunek dopasowują się oddzielnie.

Stare wartości `Borderless` i `Exclusive` w `graphics.ron` wczytują się jako
`Fullscreen`. Gra zachowuje pozostałe ustawienia, w tym zasięg. F11 jest
zarezerwowany. Jeśli w starszym pliku przypisano go do innej czynności,
gra przenosi tę czynność na wolny klawisz. Przy uruchomieniu w pełnym ekranie
gra prosi system o główny ekran, bo okno nie ma jeszcze bieżącego monitora.

W Linuksie domyślny dziennik pomija powtarzające się komunikaty
`calloop::loop_logic` o zdarzeniu dla usuniętego źródła. Ustawienie
`RUST_LOG` wyłącza ten filtr. Pozostałe ostrzeżenia są widoczne normalnie.

### Limit FPS

Domyślnie `fps_limit` wynosi 0 (bez limitu). Ustawienia obsługują też 30, 40,
45, 60, 75, 90, 120, 144, 165 i 240 FPS. Limit działa w grze i podczas testów
graficznych. Synchronizacja pionowa ma osobny przełącznik. W zwykłym menu
pętla okna reaguje na zdarzenia i zwalnia podczas bezczynności. Ładowanie
działa w trybie ciągłym.

## Automatyczny balans CPU i GPU

W zakładce **Świat** możesz wyłączyć adaptację (`adaptive`, domyślnie
włączona). Ustawienia obrazu stanowią górną granicę jakości. Gra sprawdza
czas klatek co pół sekundy. Celem jest 60 FPS lub wybrany limit FPS.
Przy włączonej synchronizacji pionowej cel wynosi najwyżej 60 FPS.

- Przy przeciążeniu CPU gra ogranicza liczbę równocześnie budowanych
  siatek i upraszcza test zasłonięcia terenu. Gdy GPU ma duży zapas czasu,
  może pominąć dodatkowy test CPU i pozostawić odrzucanie zasłoniętych
  fragmentów karcie graficznej.
- Przy przeciążeniu GPU procesor dokładniej sprawdza zasłonięcie.
  Po dwóch przeciążonych oknach pomiaru gra zmniejsza zasięg roślin i cieni
  do 80% wyboru, po dwóch kolejnych do 60%, z zachowaniem minimów z menu.
  Spada także liczba próbek chmur. Na drugim poziomie profil **Jakość** przy
  wygładzaniu **Auto** wyłącza MSAA, a przy rozmiarze cieni **Auto** używa
  mapy 1024 px. Wybory ręczne obu parametrów mają pierwszeństwo.
- Po około sześciu sekundach z zapasem czasu gra przywraca jeden poziom
  szczegółowości. Adaptacja zachowuje rozmiar okna, pole widzenia, zasięg
  terenu i opcje zapisane w `graphics.ron`.

**F3** pokazuje czas pracy aplikacji na CPU, pomiar GPU oraz poziom
redukcji detali 0–2. Kreska przy GPU oznacza brak pomiaru. Gra wykorzystuje
wtedy czas całej klatki i czas CPU. [Sposób pomiaru](wydajnosc.md).

## Style obrazu

- **Naturalny** — neutralna saturacja i kontrast, bez dodatkowego ocieplenia.
- **Vibrant** (domyślny) — mocniejsza saturacja, lekko podniesiony kontrast i cieplejsze światło.
- **Filmowy** — bardziej stonowane kolory, wyższy kontrast i cieplejsze światło.

Styl zmienia parametry materiałów terenu, wody i nieba. Zmiana kolorów
zachowuje istniejące siatki.

## Świat i cienie

Domyślny zasięg widoku to 16 chunków. Zasięg cieni można ustawić między 20%
a 100% promienia widoku. Domyślnie to 100%, czyli 256 bloków przy 16 chunkach
i 320 przy 20. Zmiana pola widzenia pozostawia wybrany zasięg. Kaskady
zachodzą na siebie, a cień na terenie stopniowo zanika w ostatnich 24% promienia.

| Profil | Wygładzanie Auto | Kaskady | Mapa cieni Auto |
| --- | --- | --- | --- |
| Wydajność (domyślny) | wyłączone | 3 | 1024 px |
| Jakość | MSAA 4× | 4 | 2048 px |

- Wygładzanie i rozdzielczość mapy można ustawić ręcznie niezależnie od profilu.
  Dostępne rozmiary to 1024, 2048 i 4096 px na kaskadę.
- **Filtrowanie cieni** wybiera filtr sprzętowy 2×2 (`light_fx: true`) lub Gaussian.
  Ruchome cienie chmur mają osobny przełącznik. Przy każdej kaskadzie gra
  sprawdza, czy cień obiektu może sięgnąć kadru. Test obejmuje również
  obiekty stojące za graczem i zapas na filtrowanie cieni.
- **Mgła dystansowa** narasta od 78% do 96% zasięgu. Na terenie i wodzie liczy
  się dystans w poziomie, więc ze szczytu widać dolinę pod graczem.
- Poświata **Bloom** ma osobny przełącznik.

Do ustalenia orientacji cieni służy stała oś prostopadła do płaszczyzny
orbity. Przy przejściu przez zenit oś się nie odwraca. Gra kompensuje ruch
siatki cieni wywołany obrotem słońca wokół środka świata. W mapie cieni
prześwity między liśćmi korzystają z filtrowania liniowego.

## Natura

- `plant_distance` wyznacza 25–100% zasięgu widoku. Domyślnie jest to
  100%. Blisko gracza widać skrzyżowane źdźbła i liście. W oddali jeden
  wielokąt na roślinę obraca się w kierunku kamery. Przy końcu zasięgu
  rośliny stopniowo znikają. Patyki i kamienie widać z bliska.
- `wind_strength` reguluje amplitudę kołysania od 0 do 200% niezależnie od
  prędkości chmur. Wiatr porusza wierzchołkami. Korzenie pozostają w miejscu.
- `ground_cover` włącza dodatkowe krótkie źdźbła. Gra omija polanę pod
  fundament, zajęte pola i kolumny zmienione przez gracza.
- `plant_shadows` włącza cienie bliskich roślin. Oba przełączniki są domyślnie
  włączone. Cienie koron drzew zależą od ustawień ogólnych.

## Niebo

Chmury tworzą ruchomą warstwę o grubości 58 bloków. Wybierz dolną granicę
od Y = 60 do Y = 320 (domyślnie 120), pokrycie 0–100% i prędkość wiatru
0–300%. Przy zerowej prędkości chmury zatrzymują się. Można je całkiem
wyłączyć. Słońce rozjaśnia brzegi chmur i zmienia ich kolor w ciągu dnia.

`src/clouds.rs` przygotowuje gęstość i oświetlenie w teksturze 3D.
`assets/shaders/clouds.wgsl` całkuje gęstość od wejścia w warstwę do
przecięcia ze zboczem, taflą wody albo końca warstwy. Jakość niska, średnia
i wysoka wyznacza limit odpowiednio 10, 18 i 36 kroków. Promień kończy się
wcześniej w gęstych partiach. Tafla wody odbija uproszczony obraz tego
samego pola gęstości. Chmury są zjawiskiem optycznym bez kolizji.

Paleniska korzystają ze wspólnych 24 klatek animacji płomieni i iskier.
Cztery najbliższe ogniska rozświetlają teren w promieniu sześciu bloków.
To lokalne światło jest uproszczone i nie tworzy osobnych map cieni.

## Renderowanie terenu

- Generator oblicza ciągłą wysokość terenu przed zaokrągleniem do bloków.
  Na stokach porównuje ją z sąsiednimi kolumnami, żeby na stromych krawędziach
  odsłonić skały i ograniczyć grubość śniegu. Układ warstw geologicznych
  jest wspólny dla obu poziomów szczegółowości, kolizji i mapy.
- Chunki mają rozmiar 16 × 16, a promień widoku wynosi 2–32 chunki (domyślnie 16 przy braku ustawień).
  Renderer pomija odległe narożniki
  kwadratu, zachowując zapas na ruch w obrębie chunka. Wierzchołek terenu
  zajmuje 24 bajty. Pozycja ma trzy składowe f32, normalna i kolor po 4 bajty,
  a UV dwie znormalizowane składowe 16-bitowe. Indeksy mają 16 bitów, jeśli
  pozwala na to liczba wierzchołków. Ściany poniżej Y = −68 trafiają
  do osobnej siatki poza przebiegiem cieni słonecznych.
  Siatki powstają w tle (`AsyncComputeTaskPool`), zaczynając od najbliższych,
  i są współdzielone między kopiami tego samego fragmentu w pętli. Zadanie
  otrzymuje ziarno, parametry i zmiany w obszarze 18 × 18 (z marginesem na AO).
  Po edycji stara siatka pozostaje do podmiany. Nieaktualne wyniki są odrzucane.
  F3 pokazuje osobno liczbę siatek i liczbę instancji w kadrze po odrzuceniu przez kamerę.
  Do cieni mogą być potrzebne również obiekty poza widokiem. F3 szacuje rozmiar atrybutów wierzchołków i indeksów unikalnych siatek,
  nie całkowite użycie RAM ani VRAM.
- Po edycji przebudowują się tylko dotknięte chunki i sąsiedzi na granicy.
- Kolizje prostopadłościanu gracza, grawitacja i skok, powrót po upadku poza mapę.
- Ręce i ciało widać z kamery gracza. Osobna kamera ortograficzna renderuje podgląd postaci w menu.
- Bloki mają 32 × 32 px, a przedmioty, postacie i moby 64 × 64 px.
  [Opis tekstur](zasoby.md) wyjaśnia podmianę PNG. Z bliska pozostają ostre piksele,
  w oddali gra płynnie miesza pięć poziomów szczegółowości atlasu.
  W pełni oświetlone sąsiadujące ściany z tym samym kafelkiem łączą się
  w prostokąty do 4 × 4 bloków. Tekstura powtarza się co blok. Narożniki
  z cieniowaniem zachowują indywidualne wierzchołki.
- Trawa ma kolorowy wierzch i osobną nakładkę boków. Spód to ziemia.
  Odcień w narożniku zależy od czterech sąsiednich kolumn. Ta sama reguła
  obowiązuje na granicy chunków i przy zawijaniu świata.
- Zwierzęta korzystają z gotowych póz współdzielonych przez osobniki gatunku.
  Symulacja rezerwuje kolejne pola 10 razy na sekundę. Renderer interpoluje
  położenie i obrót w każdej klatce, także gdy w jednym kroku symulacji
  zwierzę kończy jeden odcinek i zmienia kierunek.
- Drewno ma osobne tekstury kory i przekroju. Liście korzystają z maski alfa, a z bliska widać ukośne gałązki.
- Voxelowe ambient occlusion na narożnikach, również na granicach chunków.
- HDR, światło nieba i odbicie od gruntu liczone w shaderze, ciepłe światło niskiego słońca.
- Na dalekich siatkach gra pomija naturalne kępy trawy, patyki i otoczaki.
  Boczne gałęzie łączy z koroną drzewa i pomija zacienienie narożników,
  aby łączyć więcej ścian. Zmiany gracza są zachowywane w obu profilach.
- W obu profilach teren korzysta z `assets/shaders/terrain.wgsl`. Shader liczy rozproszone oświetlenie
  jednego słońca i nieba bez przeglądania list lokalnych świateł. Zachowuje wycięcia
  roślinności, cieniowanie narożników, mgłę i cienie zgodne z ustawieniami.

Słońce to dysk renderowany przez shader nieba, powiązany z tym samym światłem
kierunkowym, które oświetla teren. Nie jest obiektem z kolizją ani symulacją
astronomiczną. Dysk jest celowo powiększony do testów, ekspozycja jest rozjaśniona
dla czytelności tekstur. Ruch obejmuje tylko dzień i zatrzymuje się przed horyzontem.
Nie ma jeszcze nocy, księżyca ani gwiazd.

## Woda i biomy

`src/world/biomes.rs` wyznacza ukształtowanie terenu, roślinność i barwy trawy.
`src/world/water.rs` oblicza głębokość oraz buduje osobną siatkę tafli na Y = 0.
Przezroczysty materiał używa `assets/shaders/water.wgsl`. Woda pod mostem może
pozostać dostępna dla pływaka, nawet kiedy nad nim nie widać tafli.
`src/streaming.rs` przekazuje wynik budowania wody razem z terenem.

Przy zanurzeniu kamery `graphics::underwater` ustawia mgłę od 0 do 14 bloków.
Po wynurzeniu wraca ustawienie gracza. Sprawdź brzeg, widok pod wodą i mapę
w jednym przebiegu.

```sh
python3 tools/dev.py smoke lake dive map --release --shot
```

## Punkty rozszerzeń

`src/graphics.rs` przechowuje trwałe ustawienia i mapowanie stylów na uniformy.
`src/lighting.rs` buduje materiał nieba, a `src/main.rs` materiał terenu.
`assets/shaders/sky.wgsl` i `assets/shaders/terrain.wgsl` są miejscami na kolejne
efekty. `terrain_depth.wgsl` pozostaje shaderem prepassu alfa i nie musi powtarzać
kolorowania fragmentów.

[Procedury pomiarów i testy widoków](wydajnosc.md)
