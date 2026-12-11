# Changelog

Všetky významné zmeny v projekte sú zdokumentované v tomto súbore.

Formát je založený na [Keep a Changelog](https://keepachangelog.com/sk/1.1.0/),
a projekt používa [Semantic Versioning](https://semver.org/lang/cs/).

Každé vydanie od 1.0.0 (pri 1.0.0 doplnený dodatočne) začína blokom **Pokyny k aktualizácii** pre toho, kto
prevádzkuje Docker image `ghcr.io/mcsdodo/kniha-jazd-web`. Blok uvádza zmenené
premenné prostredia, migrácie databázy, stratu údajov a zmeny image. Hlavná
verzia sa zvýši, ak aktualizácia vyžaduje zásah do existujúcej konfigurácie alebo
zahodí údaje. Každá migrácia je jednosmerná: starší image otvorí aktualizovanú
databázu len na čítanie.

## [Unreleased]

### Pokyny k aktualizácii
- **Potrebný zásah:** nie
- **Premenné prostredia:** bez zmeny
- **Migrácie databázy:** žiadne
- **Strata údajov:** žiadna
- **Image, volume, port:** bez zmeny

### Zmenené
- Pri "Zostatok podľa knihy jázd" sa ukazuje reálne palivo v nádrži zo senzora Home Assistant, "(reálny zostatok N L)". Predtým sa ukazoval iba rozdiel, "(treba dotankovať N L)", z ktorého reálne palivo nebolo vidieť.

## [2.10.1] - 2026-12-02

### Pokyny k aktualizácii
- **Potrebný zásah:** nie
- **Premenné prostredia:** bez zmeny
- **Migrácie databázy:** žiadne
- **Strata údajov:** žiadna
- **Image, volume, port:** bez zmeny

### Opravené
- **Zostatok podľa knihy jázd** - Údaj v hlavičke stránky Jazdy, na `/m` a `/m/jazdy` a porovnanie "na dotankovanie" v Home Assistant sa teraz rovná zostatku poslednej jazdy v tabuľke jázd. Po tankovaní do plna je to presne objem nádrže. Predtým sa použila jedna spotreba na celý rok a plná nádrž sa ignorovala, takže ostrá databáza ukazovala 63,2 L namiesto 66,0 L. Rok bez jázd ukáže prenos z predchádzajúceho roka, nie plnú nádrž.

## [2.10.0] - 2026-12-01

### Pokyny k aktualizácii
- **Potrebný zásah:** nie
- **Premenné prostredia:** bez zmeny
- **Migrácie databázy:** žiadne
- **Strata údajov:** žiadna
- **Image, volume, port:** bez zmeny

### Zmenené
- **Prepínač PC a telefón** - Hlavička každej PC stránky má vpravo prepínač s dvoma ikonami, monitor a telefón, pri každej šírke okna. Ikona telefónu otvorí `/m`. Úvodná stránka `/m` má rovnaký prepínač v hornej lište a ikona monitora otvorí PC stránku. Prepínač nahradil odkaz Mobilná verzia, ktorý sa ukazoval len na úzkej obrazovke, a odkaz Otvoriť tabuľku (PC) na `/m`.
- **Popis zostatku paliva** - Údaj Zostatok v hlavičke stránky Jazdy a na úvodnej stránke `/m` má nový popis Zostatok podľa knihy jázd. Popis odlišuje vypočítaný zostatok od hodnoty zo senzora Home Assistant. Stĺpec Zostatok v tabuľke jázd sa nemení.

### Opravené
- **Jazda s rovnakým miestom odchodu a cieľa na telefóne** - Ak na stránke `/m/nova` vyberiete to isté miesto ako Odkiaľ aj Kam, stránka už nehľadá trasu z miesta do toho istého miesta. Takáto trasa mala 0 km a 0 min, takže začiatok bol rovnaký ako koniec a jazda dostala prázdnu mapu, ktorú `/mapa` nevedela znova vygenerovať. Teraz zadáte km a stránka vygeneruje okruh s týmito km, rovnako ako `/mapa`. Začiatok sa vypočíta z času jazdy po okruhu, tlačidlo Generovať znova nakreslí nový okruh a jazda sa uloží s okruhom ako trasou. Mimo oblastí okruhov (domov, Bratislava) zadáte začiatok sami a jazda sa uloží bez mapy. Jazda, ktorá už má prázdnu mapu, sa neopraví sama: na `/mapa` stlačte Odstrániť mapu, obnovte stránku a uložte okruh.

## [2.9.0] - 2026-11-23

### Pokyny k aktualizácii
- **Potrebný zásah:** nie
- **Premenné prostredia:** bez zmeny
- **Migrácie databázy:** žiadne
- **Strata údajov:** žiadna
- **Image, volume, port:** image, volume a port bez zmeny. Príklad `docker-compose.web.yml` odovzdá kontajneru `SYGIC_API_KEY` a `SYGIC_REFERER` z `.env` (prázdna hodnota znamená nenastavená). Server obe premenné poznal už predtým.

### Pridané
- **Miesta na telefóne** - Nová stránka `/m/miesta` ukazuje zoznam miest s hľadaním (nájde aj názvy s diakritikou, keď napíšete text bez nej). Miesto môžete premenovať, umiestniť (hľadaním adresy, ťuknutím na mapu, posunom špendlíka alebo tlačidlom Moja poloha), označiť ako domov alebo zmazať, ak ho nepoužíva žiadna jazda. Nové miesto pridáte tlačidlom Pridať miesto. Na úvodnej stránke `/m` je tlačidlo Miesta.
- **Trasa pri ručnom pridaní jazdy na telefóne** - Stránka `/m/nova` ukazuje trasu medzi miestami Odkiaľ a Kam na mape. Ak smerovanie ponúkne viac trás, ukáže ich ako tlačidlá (najrýchlejšia prvá). Ťuknutie na tlačidlo alebo na sivú čiaru vyberie trasu a začiatok a km sa prepočítajú podľa nej. Ak má server `SYGIC_API_KEY`, nad mapou je prepínač OSRM a Sygic. Uložená jazda dostane vybranú trasu, takže detail jazdy ukazuje jej mapu.
- **Spojenie jázd Fuelio ručne** - Chýbajúci riadok na stránke Fuelio aj na telefóne má tlačidlo Spojiť s nasledujúcou. Spojí ho s nasledujúcou chýbajúcou jazdou a tlačidlo Pridať ich zapíše ako jednu jazdu. Tlačidlo Rozdeliť spojené jazdy spojenie zruší. Spojenie sa neukladá. Riadky nemožno spojiť, ak medzi nimi leží jazda z knihy.
- **Filtre Fuelio na telefóne** - Stránka `/m/fuelio` ukazuje uložené filtre a tlačidlom Upraviť ich zmeníte: Min. km, prestávku, vzdialenosť a voľné spárovanie. Telefón a PC majú jedny spoločné hodnoty.

### Zmenené
- **Jedno pole miesta v dialógu Pridať na stránke Fuelio** - Začiatok aj koniec jazdy majú jedno textové pole so zoznamom miest, najbližšie prvé. Miesto do 300 m od bodu GPS pole vyplní. Inak je pole prázdne. Známy názov (aj bez diakritiky alebo inou veľkosťou písmen) je to miesto, iný text vytvorí nové miesto a pole ukáže "nové miesto".
- **Stav tachometra v zozname jázd na telefóne** - Karta jazdy ukazuje stav tachometra sivou farbou pod najazdenými km, len ako číslo. Riadok pod trasou ukazuje len účel jazdy.

### Opravené
- **Spájanie jázd Fuelio pri vzdialenosti 0 km** - Hodnota 0 v poli "a vzdialenosti do (km)" úplne zablokovala spájanie, takže pole "Spojiť pri prestávke do (min)" nemalo žiadny účinok. Vzdialenosť do 300 m sa teraz vždy počíta ako to isté miesto.

## [2.8.0] - 2026-11-05

### Pokyny k aktualizácii
- **Potrebný zásah:** nie
- **Premenné prostredia:** bez zmeny
- **Migrácie databázy:** žiadne
- **Strata údajov:** žiadna
- **Image, volume, port:** bez zmeny

### Zmenené
- **Odchýlka za rok** - Odchýlka v hlavičke na PC a na stránkach pre telefón sa teraz počíta z uzavretých období medzi tankovaniami, rovnako ako spotreba vedľa nej. Km po poslednom tankovaní ešte nemajú palivo, preto odchýlku už neznižujú. Päta exportu sa nemení: počíta sa z vytlačených súčtov km a paliva.
- **Súhrn v zozname jázd na telefóne** - Namiesto najhoršieho obdobia medzi tankovaniami ukazuje odchýlku za rok v % z TP. Ak je niektoré obdobie nad 120 % TP, súhrn ukáže upozornenie.

## [2.7.1] - 2026-11-05

### Pokyny k aktualizácii
- **Potrebný zásah:** nie
- **Premenné prostredia:** bez zmeny
- **Migrácie databázy:** žiadne
- **Strata údajov:** žiadna
- **Image, volume, port:** bez zmeny

### Pridané
- **Štatistiky na úvodnej stránke telefónu** - Úvodná stránka `/m` ukazuje štatistiky roka ako stránka na PC: najazdené km, PHM, zostatok, priemernú spotrebu a odchýlku, s Home Assistant aj reálne ODO a palivo. Ukazuje aj návrhy: upozornenie na prekročený limit s potrebnými km a návrh tankovania.

## [2.7.0] - 2026-11-05

Vydanie zlyhalo v CI na chybe testu, image `v2.7.0` ani `latest` sa nepublikoval. Rovnaké zmeny sú vo verzii 2.7.1.

## [2.6.0] - 2026-11-05

### Pokyny k aktualizácii
- **Potrebný zásah:** nie
- **Premenné prostredia:** bez zmeny
- **Migrácie databázy:** žiadne
- **Strata údajov:** žiadna
- **Image, volume, port:** bez zmeny

### Pridané
- **Verzia pre telefón** - Na adrese `/m` je jednoduchá verzia pre telefón: zoznam jázd s detailom len na čítanie a mapou trasy, pridanie jazdy z Fuelio s mapou GPS stopy a ručné pridanie jazdy. Pri ručnom pridaní je "Odkiaľ" cieľ poslednej jazdy, "Kam" je podľa polohy GPS, koniec je teraz (dá sa zmeniť) a trasa doplní začiatok a km. Poloha GPS funguje len cez HTTPS.
- **Nové miesto pri pridaní jazdy** - Dialóg "Pridať" na stránke Fuelio a stránky pre telefón ponúkajú "+ Nové miesto tu": zadáte názov a miesto dostane polohu bodu GPS. Na telefóne môže nové miesto dostať polohu aj z hľadania adresy.

### Zmenené
- **Predvolené miesto v dialógu "Pridať" (Fuelio)** - Dialóg vopred vyberie len miesto do 300 m od začiatku alebo konca GPS jazdy. Ak také miesto nie je, ponúkne nové miesto namiesto najbližšieho vzdialeného miesta.

### Opravené
- **Koniec cesty v MCP** - `list_journeys` teraz vracia ako koniec cesty čas príchodu domov (koniec poslednej jazdy), nie jej začiatok. Cesta s návratom po polnoci tak má správny dátum konca a o jednu noc viac. Ak posledná jazda nemá čas konca, koncom zostáva jej začiatok.

## [2.5.0] - 2026-10-29

### Pokyny k aktualizácii
- **Potrebný zásah:** nie
- **Premenné prostredia:** bez zmeny
- **Migrácie databázy:** žiadne
- **Strata údajov:** žiadna
- **Image, volume, port:** bez zmeny

### Zmenené
- **Voľné spárovanie vo Fuelio** - voľne spárovaná jazda teraz musí pokryť aspoň zadaný podiel km jazdy z knihy. Podiel sa nastavuje v novom poli na stránke Fuelio, predvolene 50 %; hodnota 0 vráti staré správanie. Riadok s voľným spárovaním teraz ponúka aj tlačidlo "Pridať". Staré uložené nastavenia sa načítajú bez zásahu.

### Opravené
- **Fuelio po zmazaní jazdy** - jazda z Fuelio, ktorá po zmazaní svojej jazdy v knihe padla voľne k inej jazde, sa teraz dá znova pridať: krátka jazda je "chýbajúca" a voľne spárovaný riadok má tlačidlo "Pridať".

## [2.4.0] - 2026-10-29

### Pokyny k aktualizácii
- **Potrebný zásah:** nie
- **Premenné prostredia:** bez zmeny
- **Migrácie databázy:** žiadne
- **Strata údajov:** žiadna
- **Image, volume, port:** bez zmeny

### Zmenené
- **Účel pri pridaní jazdy z Fuelio** - pole Účel v dialógu pridania jazdy teraz ponúka účely z predchádzajúcich jázd, rovnako ako v knihe jázd.

## [2.3.1] - 2026-10-29

### Pokyny k aktualizácii
- **Potrebný zásah:** nie
- **Premenné prostredia:** bez zmeny
- **Migrácie databázy:** žiadne
- **Strata údajov:** žiadna
- **Image, volume, port:** bez zmeny

### Opravené
- **Potrebné km pri prekročení limitu** - upozornenie na prekročenie limitu teraz počíta potrebné km pre najhoršie obdobie medzi tankovaniami. Predtým ich mohol skryť dobrý priemer za celý rok, a upozornenie ukázalo 0 km.

## [2.3.0] - 2026-10-20

### Pokyny k aktualizácii
- **Potrebný zásah:** nie
- **Premenné prostredia:** nová voliteľná `FUELIO_SYNC_INTERVAL_MINUTES` (predvolene `60`, `0` = vypnuté). So všetkými tromi `DROPBOX_*` server po aktualizácii synchronizuje jazdy Fuelio z Dropboxu sám, bez zásahu. Kto to nechce, nastaví `FUELIO_SYNC_INTERVAL_MINUTES=0`.
- **Migrácie databázy:** žiadne
- **Strata údajov:** žiadna
- **Image, volume, port:** bez zmeny

### Pridané
- **Export do Excelu** - vedľa tlačidla "Export pre tlač" je tlačidlo "Export do Excelu". Súbor xlsx má rovnakú hlavičku, riadky, súčty a nastavenia ako tlačový export. Mapy trás sú na druhom liste "Prílohy".
- **Jednotný tvar exportu** - v Nastaveniach, v časti "Predvoľby > Export", je voľba "Tlačiť knihu jázd vždy v jednotnom tvare" (predvolene vypnutá). Keď je zapnutá, export je vždy vzostupne (najstaršia jazda hore) a so všetkými stĺpcami, bez ohľadu na zoradenie a skryté stĺpce v tabuľke. Keď je vypnutá, export sa riadi zobrazením tabuľky ako doteraz.
- **Automatická synchronizácia Fuelio** - ak je Dropbox nastavený, server stiahne nové jazdy Fuelio aktuálneho roka sám, pri štarte a potom každých 60 minút. V januári stiahne aj jazdy minulého roka. Interval nastavíte premennou `FUELIO_SYNC_INTERVAL_MINUTES`, hodnota `0` automatickú synchronizáciu vypne. Tlačidlo "Synchronizovať z Dropboxu" zostáva.
- **Rýchle zadanie dátumu a času jazdy** - začiatok a koniec jazdy v úprave riadku majú tvar "DD.MM HH:MM" a dajú sa napísať, napríklad "9.10 1430". Ako pri natívnom poli sa upravuje po častiach: Tab presúva medzi dňom, mesiacom, hodinou a minútami, šípky hore a dole menia vybranú časť. "1430" alebo "14:30" na začiatku poľa zmení iba čas. Rok sa berie z vybraného roka. Koniec jazdy preberie rok začiatku, pri začiatku v decembri a konci v januári nasledujúci rok. Neplatný text alebo koniec pred začiatkom sa označí červeno a riadok sa neuloží.
- **Výber dátumu a času** - vedľa začiatku a konca je tlačidlo s kalendárom. V Nastaveniach ho vypnete voľbou "Zobraziť výber dátumu a času" (predvolene zapnuté).

### Zmenené
- **Fuelio si pamätá filtre** - polia "Min. km", najdlhšia prestávka a najväčšia vzdialenosť na stránke Fuelio sa ukladajú na serveri. Po obnovení stránky a na každom zariadení zostanú nastavené. Prázdne pole zostane prázdne. Filtre stavu (pills) sa neukladajú.
- **Odchýlka v hlavičke za celý rok** - hodnota "Odchýlka" nad tabuľkou ukazuje celý rok, rovnako ako "Odchýlka od TP" v exporte (napríklad 115,2 % z TP). Predtým ukazovala najhoršie obdobie medzi tankovaniami ako % nad TP (napríklad 20,0 %). Kontrola zákonného limitu 20 % zostáva pre každé obdobie zvlášť: varovanie a návrh kompenzačných jázd sa nemenia.
- **Sekcia "Predvoľby" v Nastaveniach** - sekcia "Vzhľad" sa volá "Predvoľby" a má tri časti: "Vzhľad", "Nové záznamy" a "Export". Voľba "Automaticky vyplniť časy podľa poslednej trasy" sa presunula z časti "Nastavenia spoločnosti" do časti "Nové záznamy".

### Opravené
- **Návrh tankovania väčší ako nádrž** - pri dlhom období od posledného plnenia nádrže navrhoval "Návrh tankovania" a Magic Fill viac litrov, než sa zmestí do nádrže (napríklad 70 L do 66 L nádrže). Ak návrh prekročí 96 % objemu nádrže, aplikácia teraz navrhne náhodnú hodnotu medzi 90 % a 96 % objemu (pri 66 L nádrži 59,4 až 63,4 L). Spotreba sa vtedy môže dostať pod 105 % normy z TP.

## [2.2.0] - 2026-10-09

### Pokyny k aktualizácii
- **Potrebný zásah:** nie
- **Premenné prostredia:** bez zmeny
- **Migrácie databázy:** žiadne
- **Strata údajov:** žiadna
- **Image, volume, port:** bez zmeny

### Pridané
- **Okruh v Bratislave** - jazda s rovnakým začiatkom a cieľom v Bratislave vygeneruje na mape okruh cez mestské časti Bratislavy. Okruh začína a končí na mieste jazdy a jeho dĺžka zodpovedá km jazdy. Doteraz generátor vždy kreslil okruh okolo domova. Pre miesto mimo domova a Bratislavy mapa ukáže "Pre toto miesto generátor nemá kandidátov." Generátor pre Bratislavu potrebuje službu OSRM (`router.project-osrm.org`).
- **Číslované body trasy** - každý medziľahlý bod trasy na mape má číslo podľa poradia, takže pri presúvaní bodov je poradie vidieť.
- **Špendlíky na mape trasy** - začiatok trasy má zelený špendlík A, koniec červený špendlík B, body trasy majú čísla. Okruh má jeden špendlík A pre začiatok aj koniec. Každý špendlík aj bod sa dá presunúť v každom režime. Presunutý začiatok alebo koniec zmení len trasu na mape, nie miesta jazdy v knihe jázd.
- **Okruh: km a počet zastávok** - na mape okruhu sú vedľa tlačidla "Generovať znova" dve nové polia: "Km okruhu" (predvolene km jazdy) a "Zastávky" ("Auto" alebo pevný počet 1 až 10). Zmena poľa vygeneruje okruh znova. Uložená trasa zapíše do jazdy km nakreslenej trasy.
- **Fuelio: nastaviteľné spájanie jázd** - nad tabuľkou na stránke Fuelio sú dve nové polia: najdlhšia prestávka (predvolene 60 min) a najväčšia vzdialenosť (predvolene 2 km), pri ktorých sa dve jazdy Fuelio spoja do jedného riadku. Jazdu, ktorú Fuelio rozdelilo pri dlhšej zastávke, tak spojíte a tlačidlom "Pridať" zapíšete ako jednu jazdu. Vyššia prestávka platí aj pre jazdy, ktoré patria k jazde v knihe (tie sa spoja vždy pri prestávke do 90 min).

### Opravené
- **Upravený okruh zostane okruhom** - po presunutí, pridaní alebo odstránení bodu okruhu stránka mapy zobrazila chybu "Miesto odchodu alebo príchodu nie je umiestnené na mape." a okruh skončil v poslednom bode, bez cesty späť na začiatok. Teraz okruh zostane uzavretý, chyba sa nezobrazí, stránka ponechá ovládanie okruhu a uloží ho ako okruh. Presunutý bod už nemá meno pôvodného miesta: zoznam zastávok ho ukáže ako "Bod N".
- **Cesta tam a späť a body trasy** - ak zlyhala trasa po zaškrtnutí "Cesta tam a späť", tlačidlo uložiť mohlo uložiť jednosmernú trasu ako cestu tam a späť. Úprava bodu, keď cesta tam a späť nebola zobrazená ako dve časti, stratila body cesty späť. Po uložení stránka pracovala so starým zoznamom bodov. Všetko je opravené.
- **Presúvanie bodov nového okruhu** - novo vygenerovaný okruh má body, ktoré sa dajú presunúť. Doteraz ich mal len uložený okruh.

## [2.1.0] - 2026-10-08

### Pokyny k aktualizácii
- **Potrebný zásah:** nie
- **Premenné prostredia:** nové, voliteľné: `DROPBOX_APP_KEY`, `DROPBOX_APP_SECRET`, `DROPBOX_REFRESH_TOKEN` a `FUELIO_DROPBOX_FOLDER` (predvolene `/Apps/Fuelio/routes`). Stránka `/fuelio` a jej položka v menu sú dostupné, len ak sú nastavené všetky tri premenné `DROPBOX_*`. Bez nich sa nič nemení: menu stránku neukáže a server príkazy Fuelio odmietne.
- **Migrácie databázy:** jedna, `2026-10-08-100000_fuelio_ignored_drives`: nová tabuľka `fuelio_ignored_drives` (jazdy Fuelio, ktoré používateľ ignoruje). Existujúce údaje sa nemenia. Starší image otvorí aktualizovanú databázu len na čítanie.
- **Strata údajov:** žiadna
- **Image, volume, port:** image, volume a port bez zmeny. Nová stránka `/fuelio` číta priečinok `<DATA_DIR>/fuelio`, ktorý plní synchronizácia z Dropboxu. Samotný priečinok bez premenných `DROPBOX_*` stránku nezapne. Príklad `docker-compose.web.yml` odovzdá kontajneru štyri nové premenné z `.env` (prázdna hodnota znamená nenastavená).

### Pridané
- **Fuelio - kontrola jázd (POC)** - nová stránka porovná jazdy, ktoré zaznamenala aplikácia Fuelio (GPS), s knihou jázd. Stránka potrebuje Dropbox (premenné `DROPBOX_*`), inak ju menu neukáže. Jazdy Fuelio (`route-*.data`) stiahne do `<DATA_DIR>/fuelio` synchronizácia z Dropboxu. Každý riadok je jazda Fuelio a jazda v knihe, ku ktorej patrí. Hlavný výstup sú jazdy Fuelio, ktoré v knihe chýbajú. Jazda v knihe bez záznamu Fuelio sa nezobrazí. Stránka ukáže aj rozdiel v čase a km a jazdy, ktorých GPS stopa nejde po uloženej trase. Jazdu, z ktorej Fuelio zaznamenalo len časť (napr. len cestu späť), spáruje s uloženou trasou a označí "Čiastočné GPS". Jazdu Fuelio, ktorá sa nedá spárovať presne, priradí k jazde v knihe v rovnakom čase a na rovnakom mieste alebo trase a označí "Voľné spárovanie". Tlačidlo "Prepísať" pri spárovanej jazde nahradí vybrané údaje jazdy hodnotami z GPS: začiatok, koniec, vzdialenosť (celé km, posunie tachometer neskorších jázd, s rovnakým potvrdením ako na stránke Mapa) a trasu. Tlačidlo "Pridať" pri jazde, ktorá v knihe chýba, ju zapíše ako novú jazdu: čas a km z GPS, začiatok a cieľ sa navrhnú podľa najbližšieho miesta (dajú sa zmeniť), účel sa doplní ručne, GPS stopa sa uloží ako trasa. Tlačidlo "Synchronizovať z Dropboxu" stiahne jazdy Fuelio vybraného roka, ktoré v `<DATA_DIR>/fuelio` ešte nie sú (potrebné premenné `DROPBOX_*`). Filter podľa km (predvolene od 15 km), stavu a "len diaľnica". Jazdu, ktorá do knihy nepatrí (napr. súkromnú), skryje tlačidlo "Ignorovať" (preškrtnuté oko). Ignorované jazdy ukáže filter "Ignorované" a tam sa ignorovanie dá zrušiť. Ignorovanie platí pre vybrané vozidlo. Mapa ukazuje vybraný riadok, po načítaní prvý riadok. Stav a upozornenia sú ikony v stĺpci Stav. Legenda nad tabuľkou vysvetľuje každú ikonu. Ak dáte myš na ikonu, ukáže sa jej názov.
- **Kopírovanie opačnej trasy** - pri každej jazde je nové tlačidlo, ktoré vytvorí novú jazdu so zamenenými miestami (cesta späť). Dátum a vzdialenosť sa preberú ako pri kopírovaní, účel dostane predponu "Kopírované: ". GPS trasa sa nekopíruje. Ak je zapnuté automatické vypĺňanie časov, časy sa dopočítajú podľa predchádzajúcich jázd na opačnej trase.

### Zmenené
- **Hlavička na úzkej obrazovke** - ak sa položky menu, vozidlo a rok nezmestia do jedného riadku, hlavička sa zalomí do viacerých riadkov. Doteraz bola stránka v úzkom okne širšia ako okno.
- **Tmavý režim** - posuvníky a ďalšie prvky prehliadača majú tmavú farbu.
- **Čas dokladu mimo jazdy** - ak je čas priradeného dokladu (tankovanie alebo iné náklady) mimo času jazdy, kniha jázd zvýrazní bunku s časom jazdy a ⚠ v nej povie, ktorý doklad a ktorý čas nesedia, napr. "Čas dokladu o tankovaní (28.09. 18:43) je mimo času jazdy (28.09. 17:30 - 28.09. 18:38)." Doteraz bol pri litroch len všeobecný ⚠ "nesúlad údajov".

## [2.0.0] - 2026-10-05

### Pokyny k aktualizácii
- **Potrebný zásah:** áno. Pred nasadením urobte zálohu databázy. Aplikácia pred migráciou uloží aj vlastnú zálohu `<DATA_DIR>/backups/kniha-jazd-backup-*-pre-migration-v2.0.0.db`.
- **Premenné prostredia:** bez zmeny
- **Migrácie databázy:** 2 nové. `2026-10-05-100000_places_as_entities`: miesta sú samostatné záznamy a jazdy aj uložené trasy na ne odkazujú cez ID. `2026-10-05-110000_add_place_is_home`: pridá stĺpec `places.is_home` a jedinečný čiastočný index, údaje nemení. Žiadne miesto nie je domov, kým ho používateľ neoznačí. Migrácie sú jednosmerné: starší image otvorí databázu len na čítanie a jazdy v nej nenačíta, lebo stĺpce `origin` a `destination` už neexistujú. Späť vedie len ručná obnova zálohy: zastavte kontajner, skopírujte `<DATA_DIR>/backups/kniha-jazd-backup-*-pre-migration-v2.0.0.db` cez `<DATA_DIR>/kniha-jazd.db` a spustite starší image.
- **Strata údajov:**
  - Rôzne zápisy jedného miesta (napr. "Kosice" a "Košice") sa zlúčia do jedného miesta s najčastejším zápisom. Ostatné zápisy sa stratia a každá jazda ukáže názov miesta.
  - Uložené trasy, ktoré sa po zlúčení zápisov miesta ocitnú na jednej dvojici miest, sa spoja do jednej trasy. Ostane trasa najnovšej jazdy na tej dvojici, inak prvá podľa `id`.
  - Uložené trasy, ktoré nepoužíva žiadna jazda, sa zmažú. Doteraz sa nikde nezobrazovali.
  - Prázdny začiatok alebo cieľ jazdy dostane miesto `Neznáme miesto`.
  - Uložená trasa s prázdnym začiatkom alebo cieľom sa zmaže. Jazda ostane a dostane `Neznáme miesto`.
  - Miesto jazdy bez súradníc sa stane miestom bez polohy, označeným "Treba doplniť polohu".
- **Image, volume, port:** nová cesta `/mcp` na tom istom porte (MCP len na čítanie, bez prihlásenia, ako `/api/rpc`). Ak reverzná proxy prepúšťa len vybrané cesty, pridajte `/mcp`. Image sa zostavuje s Rust 1.88.

### Pridané
- **Karta Miesta** - zoznam všetkých miest s pridaním, premenovaním, určením polohy a zmazaním. Miesto sa dá zmazať, len ak ho nepoužíva žiadna jazda. Miesto bez polohy je označené "Treba doplniť polohu".
- **Domov** - jedno miesto sa dá označiť ako domov ikonou domčeka na karte Miesta. Označenie sa dá presunúť na iné miesto.
- **Rozhranie MCP len na čítanie** - na adrese `/mcp` môže AI asistent čítať vozidlá, jazdy a cesty v rozsahu dátumov. Cesta sa začína jazdou z domova a končí nasledujúcou jazdou späť domov. Rozhranie nič nezmení. Má len tri nástroje: `list_vehicles`, `list_trips`, `list_journeys`. Ak reverzná proxy prepúšťa len vybrané cesty, pridajte `/mcp`.

### Zmenené
- **Nadpis v hlavičke** - názov aplikácie je teraz odkaz na knihu jázd. Samostatná karta Kniha jázd zmizla.
- **Jazda prijme len existujúce miesto** - pole Odkiaľ a Kam v jazde ponúka len miesta z karty Miesta. Neznámy text jazdu neuloží. Nové miesto najprv pridajte na karte Miesta.
- **Premenovanie miesta platí pre všetky jazdy** - aj pre minulé roky, ktoré už boli vytlačené. Premenovanie na názov, ktorý už iné miesto má, skončí chybou. Miesta sa nezlučujú.
- **Druh trasy podľa miesta** - mapa rozhodne medzi okružnou a priamou trasou podľa toho, či je začiatok a cieľ to isté miesto, nie podľa textu.

### Opravené
- **CORS porovná celú adresu** - prehliadač smie volať `/api/rpc` a `/mcp` z inej stránky, len ak je jej hostiteľ `localhost` alebo súkromná adresa IPv4 (10.x, 172.16-31.x, 192.168.x, 127.x). Doteraz stačil začiatok textu, takže prešla aj stránka `http://localhost.evil.com` alebo `http://10.evil.com`.

## [1.3.0] - 2026-10-02

### Pokyny k aktualizácii
- **Potrebný zásah:** nie
- **Premenné prostredia:** bez zmeny
- **Migrácie databázy:** žiadne
- **Strata údajov:** žiadna
- **Image, volume, port:** bez zmeny

### Zmenené
- **Home Assistant: zrozumiteľnejšie rozdiely** - rozdiel tachometra teraz hovorí "X km chýba v knihe jázd" alebo "Y km treba najazdiť". Pri zostatku paliva sa namiesto reálnej hodnoty zobrazí, koľko "treba dotankovať" (alebo o koľko litrov je v nádrži viac), aby reálny stav sedel s vypočítaným zostatkom.

### Opravené
- **Paperless: chyba 401 pri viac ako 100 dokladoch** - ak Paperless beží za reverznou proxy s HTTPS, vracia odkaz na ďalšiu stranu výsledkov s `http://`. Aplikácia tento odkaz nasledovala, pri presmerovaní na `https://` stratila token a Paperless odpovedal "Paperless returned status 401". Aplikácia teraz zostaví adresu každej strany z nastavenej adresy Paperless.

## [1.2.0] - 2026-09-29

### Pokyny k aktualizácii
- **Potrebný zásah:** nie
- **Premenné prostredia:** bez novej premennej. Zmena správania: `SYGIC_API_KEY` už nemení predvolenú službu. Predvolene trasy počíta OSRM aj s kľúčom; Sygic sa vyberá na stránke Mapa.
- **Migrácie databázy:** 1 nová (`trip_routes.provider`). Uloženým trasám doplní službu, ktorá ich vypočítala, ak sa dá dokázať: trasy uložené pred 2026-09-29 07:39 UTC dostanú OSRM, trasy s vyhnutím sa spoplatneným cestám dostanú Sygic, ostatné ostanú bez údaja. Návrat na starší image otvorí databázu len na čítanie. Späť vedie záloha `<DATA_DIR>/backups/kniha-jazd-backup-*-pre-migration-v1.2.0.db`, ktorú aplikácia uloží pred migráciou.
- **Strata údajov:** žiadna
- **Image, volume, port:** bez zmeny

### Pridané
- **Výber služby na výpočet trasy** - na stránke Mapa pribudol výber "Smerovanie: OSRM (OpenStreetMap) / Sygic". Zobrazí sa, ak server má nastavené `SYGIC_API_KEY`. Zmena pri priamej trase trasu hneď prepočíta. Pri okružnej trase platí pre ďalšie "Regenerovať". Predvolená služba je teraz OSRM, aj keď server má `SYGIC_API_KEY`: mapa Sygic ešte nemá tunel Višňové, preto trasy cez Žilinu počítala inak. Sygic vyberte, ak sa chcete vyhnúť spoplatneným cestám. Uložená trasa si pamätá službu, ktorá ju vypočítala, a po otvorení ju znova vyberie. Prepnutie na OSRM zruší vyhnutie sa spoplatneným cestám, lebo OSRM ho nepozná.

### Zmenené
- **Jedno tlačidlo "Uložiť a použiť vzdialenosť"** - na stránke Mapa nahradilo tlačidlá "Uložiť mapu" a "Použiť vzdialenosť". Uloží trasu a zapíše jej vzdialenosť do jazdy naraz, pri každom druhu trasy: priamej, tam a späť aj okružnej. Ak sa vzdialenosť mení, aplikácia najprv ukáže dopad na odometer a spotrebu. Zrušenie nezapíše nič.
- **Vzdialenosť z mapy v celých km** - do jazdy sa zapisuje vzdialenosť trasy zaokrúhlená na celé km (25,634 sa zapíše ako 26). Mapa si ponecháva presnú vzdialenosť. Ak sa vzdialenosť jazdy zhoduje s mapou, upozornenie na odchýlku sa nezobrazí.

## [1.1.0] - 2026-09-29

### Pokyny k aktualizácii
- **Potrebný zásah:** nie
- **Premenné prostredia:** pridaná `SYGIC_API_KEY` (voliteľná; s ňou počíta mapy trás služba Sygic Routing API a mapa ponúkne vyhnúť sa spoplatneným cestám po krajinách, bez nej mapa ďalej používa verejný OSRM); pridaná `SYGIC_REFERER` (voliteľná; hlavička `Referer` pre kľúč Sygic s obmedzením na referer); pridaná `KNIHA_JAZD_MOCK_ROUTER` (len pre integračné testy, na produkcii nenastavovať)
- **Migrácie databázy:** 1 nová. Návrat na starší image otvorí databázu len na čítanie. Späť vedie záloha `<DATA_DIR>/backups/kniha-jazd-backup-*-pre-migration-v1.1.0.db`, ktorú aplikácia uloží pred migráciou.
- **Strata údajov:** žiadna
- **Image, volume, port:** bez zmeny

### Pridané
- **Vyhnúť sa spoplatneným cestám po krajinách** - na stránke Mapa pri priamej trase (aj pri ceste tam a späť) zaškrtnete krajinu, napríklad CZ, a trasa sa prepočíta bez jej spoplatnených ciest. Cesty ostatných krajín ostanú. Voľba je dostupná, ak server má nastavené `SYGIC_API_KEY`. Uložená trasa si pamätá zaškrtnuté krajiny.

### Opravené
- **Obnovenie zálohy zo staršej verzie aplikácie** - po obnovení takej zálohy (napríklad automatickej zálohy pred migráciou) aplikácia zlyhávala s chybou databázy, kým sa server nereštartoval. Obnovená databáza sa teraz hneď aktualizuje na aktuálnu verziu. Zálohu z novšej verzie aplikácie (napríklad po návrate na starší image) aplikácia neobnoví a vysvetlí prečo. Neobnoví ani súbor, ktorý nie je platná záloha knihy jázd. Obnovenie zálohy tiež už nemôže naraziť na zápis, ktorý práve prebieha.

## [1.0.0] - 2026-09-12

### Pokyny k aktualizácii
Tento blok bol doplnený dodatočne, po vydaní 1.0.0.

- **Potrebný zásah:** áno
- **Premenné prostredia:** odstránená `GEMINI_API_KEY` (aplikácia ju ignoruje)
- **Migrácie databázy:** 7 nových. Návrat na 0.44.0 otvorí databázu len na čítanie. Späť vedie záloha `<DATA_DIR>/backups/kniha-jazd-backup-*-pre-migration-v1.0.0.db`, ktorú aplikácia uloží pred migráciou.
- **Strata údajov:** tabuľka `receipts` (miestne doklady) sa zruší. Doklady priradené k jazde ostanú ako odkazy na Paperless, ostatné sa zahodia.
- **Image, volume, port:** bez zmeny. Ak ste do kontajnera pripájali priečinok s dokladmi, aplikácia ho už nečíta.

Pred aktualizáciou:
1. Ak ešte potrebujete miestne doklady, vyexportujte ich: `sqlite3 -header -csv data/kniha-jazd.db "SELECT * FROM receipts;" > receipts.csv`

Po aktualizácii:
1. Odstráňte `GEMINI_API_KEY` z compose súboru.
2. Voliteľne odstráňte pripojenie priečinka s dokladmi.

### Pridané
- **Miesta** — v nastaveniach pribudla sekcia „Miesta“ so zoznamom všetkých miest, ktoré sa v tvojich jazdách vyskytujú. Zoznam sa vytvára priamo zo zapísaných jázd, takže nič nemusíš pridávať ručne a na žiadne miesto sa nezabudne. Každému miestu vieš určiť bod na mape — vyhľadáš adresu a vyberieš si z ponuky, alebo špendlík umiestniš kliknutím do mapy a presunieš presne tam, kam patrí. Uloží sa vždy len to, čo sám potvrdíš. V nadpise vidíš, koľko miest už svoj bod má, a tie bez neho sú v zozname prvé, takže sa dá prejsť odhora nadol. Zároveň sa ponuka v poliach „Odkiaľ“ a „Kam“ berie z tohto spoločného zoznamu — miesto, ktoré si prvýkrát zapísal pri jednom aute, ti aplikácia ponúkne aj pri ostatných, a rôzne zápisy toho istého miesta sa v ponuke zlúčia do jednej položky.
- **Mapa trasy sleduje skutočné miesto odchodu a príchodu** — trasa na mape sa už nekreslí ako náhodná okružná jazda z domovskej obce, ale podľa toho, čo je zapísané v poliach „Odkiaľ“ a „Kam“. Ak sú rovnaké, mapa zostáva okružnou trasou ako doteraz; inak vedie priamo z jedného miesta do druhého. Súradnice sa berú zo zoznamu Miesta — ak niektoré z nich ešte nemá určený bod na mape, otvorí sa rovno tu dialóg na jeho umiestnenie, bez odchodu zo stránky. Pre priamu trasu bez medzizastávky aplikácia ponúka aj viacero trás na výber zoradených od najrýchlejšej a trasu možno doladiť potiahnutím čiary myšou, čím sa pridá medzizastávka.
- **Cesta tam a späť na mape trasy** — pri vytváraní trasy v režime „Priamo“ pribudlo políčko „Cesta tam a späť“. Po zaškrtnutí sa trasa dopočíta späť do miesta odchodu, takže jazdu zapísanú ako jeden riadok vieš porovnať so skutočne okružnou trasou namiesto jednosmernej. Voľba sa ukladá spolu s trasou, takže po opätovnom otvorení mapy k danej jazde sa políčko vráti do stavu, v akom si ho uložil.
- **Upozornenie na nesúlad tachometra** — v knihe pribudlo červené upozornenie pri zázname, ktorého stav tachometra nesedí so zapísanými kilometrami. Rozdiel počítaného úseku a zapísaného počtu kilometrov vidíš priamo v popise pri stĺpci ODO, takže je zrejmé, o koľko kilometrov ide. Druhé upozornenie sa objaví pri dátume, ak má rovnaký dátum a čas viac jázd — poradie takých riadkov potom určí poradie zápisu, nie poradie jazdenia, a práve tam sa nesúlad tachometra rád skryje. Obe upozornenia sú len upozornenia: záznam sa vždy uloží, aby sa dala oprava spraviť po krokoch. Počet označených riadkov nájdeš v legende nad tabuľkou.
- **Cesta tam a späť sa počíta ako dve samostatné trasy** - pri zaškrtnutej voľbe "Cesta tam a späť" sa cesta tam a cesta späť hľadajú zvlášť. Pre každú stranu tak dostaneš vlastnú ponuku trás zoradenú od najrýchlejšej a vyberáš si na každej strane samostatne, takže cesta domov môže viesť inou cestou než cesta tam. Odchýlka od zapísaných kilometrov sa počíta z oboch vybraných strán spolu. Na mape je cesta tam modrá a cesta späť oranžová. Medzizastávka pridaná potiahnutím čiary zostane na tej strane, na ktorej si ju pridal.
- **Vzdialenosť trasy vieš zapísať do jazdy** - na mape pribudlo tlačidlo "Použiť vzdialenosť", ktoré zapíše vypočítanú vzdialenosť trasy do počtu kilometrov jazdy. Pred zápisom aplikácia ukáže, čo sa zmení: nový počet kilometrov, spotrebu obdobia pred zmenou a po nej, odchýlku od hodnoty v TP a upozornenie, ak sa obdobie dostane nad zákonný limit 20 %. Rovnako ukáže, o koľko sa posunie stav tachometra všetkých neskorších jázd toho istého roka. Bez potvrdenia sa nezapíše nič.
- **Potvrdenie nesúladu pri doklade z Paperless zostáva uložené** -- ak priradíš doklad k jazde, ktorej údaje nesedia, a nesúlad potvrdíš, aplikácia si to zapamätá. V knihe sa pri takom zázname ukáže značka "potvrdené" namiesto upozornenia na nesúlad. Potvrdenie vieš zrušiť na stránke Doklady tlačidlom pri doklade, priradenie pritom zostane. Doteraz sa potvrdenie zahodilo a upozornenie sa vrátilo pri každom načítaní.
- **Upozornenie na dátum a čas dokladu platí aj pre doklady z Paperless** -- ak dátum a čas dokladu nespadá do času jazdy, kniha záznam označí. Doteraz to vedeli len miestne doklady. Pri priradení sa dátum a čas dokladu odloží, takže neskoršia zmena v Paperless sa v knihe neprejaví. Ak doklad k jazde priraďuješ a dátum nesedí, aplikácia ti nesúlad ponúkne rovno potvrdiť, takže upozornenie v knihe vieš vypnúť.

### Zmenené
- **Úprava, pridanie aj vymazanie záznamu môžu posunúť tachometer neskorších záznamov** - predtým sa to dialo potichu, na riadkoch, ktorých si sa vôbec nedotkol, a bez opýtania. Teraz úprava počtu kilometrov alebo stavu tachometra, nový záznam aj vymazanie záznamu posunú stav tachometra všetkých neskorších záznamov toho istého roka o rovnaký rozdiel, ale až po tom, čo aplikácia vopred ukáže presné riadky a o koľko kilometrov sa ich tachometer zmení, a ty to potvrdíš. Pridanie záznamu na koniec aktuálneho roka nič neposúva a nič sa nepýta. Hromadný prepočet celého roka zostal ako samostatný príkaz s dvoma krokmi: náhľad, ktorý vypíše, ktoré riadky a na aké hodnoty by zmenil, a nezapíše nič, a zápis, ktorý spustíš až po schválení náhľadu. Spúšťa sa cez rozhranie RPC a v aplikácii preň nie je tlačidlo, lebo prepísanie celého reťazca by zmazalo aj upozornenia na nesúlad tachometra - a práve tie chybu ukazujú. Kým máš niektorý záznam otvorený na úpravu, tlačidlá, ktoré by posunuli jeho tachometer - nový záznam, vloženie nad, kopírovanie a odstránenie - sú neaktívne, takže sa otvorený riadok nedá uložiť s číslom, ktoré medzitým prestalo platiť. Neaktívne sú aj krátku chvíľu po kliknutí na odstránenie, kým sa neukáže potvrdenie - v tej chvíli sa nedá otvoriť na úpravu ani žiadny iný záznam. Ak zadáš stav tachometra nižší, než má predchádzajúci záznam, aplikácia zápis odmietne a napíše dôvod, nielen že sa záznam nepodarilo uložiť.

### Opravené
- **Doklady o tankovaní priradené pred zavedením viacerých dokladov na jazdu boli označené ako "iné náklady"** -- pri prechode na viac dokladov sa staré priradenia z Paperless označili nesprávne, takže kniha hlásila chýbajúci doklad o tankovaní aj pri jazdách, ktoré doklad mali. Aktualizácia ich opraví pri migrácii, ešte pred zrušením tabuľky miestnych dokladov. V tvojej knihe sa tým opraví 11 priradení a zmizne 11 nesprávnych upozornení.
- **Stĺpec "Km pred" teraz vždy nadväzuje na predchádzajúci riadok** - o poradí jázd rozhodovali tri rôzne pravidlá, dve z nich v prehliadači. Pri jazdách s rovnakým dátumom a časom tak tabuľka mohla ukázať iné poradie, než z akého sa počítal stav tachometra na začiatku jazdy. Poradie teraz určuje jediné pravidlo v backende: dátum a čas, potom čas zápisu, potom stav tachometra, potom identifikátor záznamu. V knihe sa tým zmenilo poradové číslo 62 záznamov z rokov 2023 až 2025, rok 2026 zostal nedotknutý. Vždy ide len o preusporiadanie jázd s rovnakým dátumom a časom - žiadny dátum, trasa, počet kilometrov ani stav tachometra sa nemení.
- **Úprava riadku brala stav tachometra zo susedného riadku na obrazovke** - predvyplnený stav tachometra sa čítal z riadku nad upravovaným záznamom, teda z toho, čo bolo práve zobrazené. Teraz ho dodáva backend z toho istého poradia, z akého sa počíta aj stĺpec "Km pred", takže sa obe čísla nemôžu rozísť.
- **Generovanie mapy trasy zlyhalo so všeobecnou chybou** - požiadavky na verejný smerovací server (OSRM) neobsahovali hlavičku identifikujúcu aplikáciu, server preto odpovedal chybou 403 Forbidden. Požiadavky teraz posielajú identifikáciu, takže sa mapa vygeneruje.
- **Našepkávač trás ponúkal miesta, ktoré už v knihe nie sú** — polia „Odkiaľ“ a „Kam“ ponúkali aj dvojice, ktorých jazdy boli medzičasom vymazané, vrátane prázdnej položky a preklepov opravených len pri jazdách; takáto dvojica navyše predvyplnila počet kilometrov pre trasu, ktorá v knihe neexistuje. Ponuka miest aj predvyplnená vzdialenosť teraz vychádzajú priamo zo zapísaných jázd.
- **Desatinné kilometre nemali živý náhľad** - ak si do počtu kilometrov zapísal desatinné číslo, napríklad 100,5, backend takú požiadavku odmietol a riadok nedostal ani spotrebu, ani zostatok. Počet kilometrov je teraz desatinné číslo na celej ceste od políčka až po výpočet, takže náhľad odpovie rovnako na celé aj na desatinné kilometre.
- **Slovenské texty s počtami sa neskloňovali** — používala sa jedna podoba pre všetky čísla, takže sa zobrazovalo „1 výskytov“ alebo „Spracovaných 1 dokladov“. Počet jeden aj počty dva až štyri teraz dostávajú správny tvar — „1 výskyt“, „2 výskyty“, „Spracovaný 1 doklad“.
- **Medzizastávka pridaná na ceste späť skončila na ceste tam** - pri okružnej trase sa nová zastávka umiestňovala vždy do cesty tam, aj keď si ju pridal potiahnutím čiary na ceste späť. Obe strany sa teraz počítajú zvlášť, takže zastávka zostane tam, kam si ju dal.
- **Tlačidlo "Prepočítať" zostalo aktívne aj bez určeného miesta** - ak si dialóg na umiestnenie miesta zavrel klávesom Esc, tlačidlo sa dalo stlačiť, ale nič sa nestalo. Teraz je neaktívne a na stránke sa ukáže, ktoré miesto ešte nemá bod na mape, aj s tlačidlom na jeho umiestnenie.
- **Uložená mapa ukazovala odchýlku voči starej vzdialenosti** - cieľová vzdialenosť sa brala z hodnoty uloženej spolu s mapou, takže po zmene počtu kilometrov jazdy mapa naďalej hlásila odchýlku voči starému číslu. Berie sa teraz priamo z jazdy.
- **Znovu otvorená uložená cesta tam a späť sa kreslila ako jedna čiara** - po opätovnom otvorení uloženej mapy sa cesta tam a cesta späť neodlišovali farbou a medzizastávka na ceste späť nemala úchytku, takže sa nedala posunúť ani odstrániť. Potiahnutie čiary na ceste späť navyše zmenilo okružnú trasu na jednosmernú. Mapa teraz uloženú trasu pri otvorení rozdelí v mieste otočky, takže obe strany majú hneď vlastnú farbu aj úchytky, rovnako ako pri prvom výpočte trasy.

### Odstránené
- **Miestne skenovanie dokladov a AI rozpoznávanie (Gemini)** -- z aplikácie zmizlo skenovanie blokov z priečinka, rozpoznávanie textu cez Gemini aj miestna záložná cesta pre doklady. Paperless-ngx je teraz jediný zdroj dokladov. Ak Paperless nie je nastavený, aplikácia funguje ďalej bez dokladov a stránka Doklady zobrazí návod na jeho nastavenie.
- **Tabuľka `receipts` sa pri aktualizácii zruší** -- miestne doklady sa nenávratne zahodia. Doklady priradené k jazde ostávajú ako odkazy na Paperless; ostatné riadky zmiznú. Ak ich ešte potrebujete, vyexportujte si ich **pred** aktualizáciou: `sqlite3 -header -csv data/kniha-jazd.db "SELECT * FROM receipts;" > receipts.csv`. Aplikácia pred migráciou uloží zálohu do `<DATA_DIR>/backups/kniha-jazd-backup-*-pre-migration-*.db` a nikdy ju nemaže, takže sa z nej dá tabuľka prečítať cez `sqlite3`. Obnova zálohy doklady nevráti -- nová verzia pri štarte znova spustí migrácie a tabuľku znova zruší.

## [0.44.0] - 2026-09-04

### Pridané
- **Kopírovanie záznamu** — pri každom zázname pribudla ikona kopírovania, ktorá vytvorí nový riadok s dnešným dátumom a rovnakou trasou, počtom kilometrov, účelom a časom odchodu aj príchodu. ODO sa dopočíta z predchádzajúceho stavu. Palivo, energia ani náklady sa nekopírujú — tankovanie je jednorazová udalosť, nie vlastnosť trasy. Nový riadok sa otvorí v režime úprav, takže sa dá pred uložením doladiť. Ak je zobrazený iný rok než aktuálny, záznam dostane 31.12. daného roka (pri budúcom roku 1.1.), aby zostal viditeľný v otvorenej knihe.
- **Priebežný image `:main`** — vetva `main` sa po každom úspešnom teste automaticky publikuje ako `ghcr.io/mcsdodo/kniha-jazd-web:main`, takže je možné vyskúšať najnovšie zmeny ešte pred vydaním. Konkrétny commit sa dá pripnúť tagom `:main-<sha>`. Tag `:latest` naďalej znamená posledné vydanie.

### Odstránené
- **Desktopová aplikácia sa končí** — ďalej sa vyvíja a vydáva len webová verzia bežiaca v Dockeri, ktorú otvoríš v prehliadači na adrese svojho homelabu. Nové inštalátory ani automatické aktualizácie už nebudú; existujúca desktopová inštalácia bude fungovať ďalej, ale žiadnu ďalšiu aktualizáciu nedostane a nové funkcie do nej nepribudnú. Údaje zostávajú v tvojej databáze — prenesieš ich tak, že súbor skopíruješ do priečinka `/data` serverovej inštancie, prípadne obnovíš zo zálohy.
- **Presun databázy do vlastného priečinka** — voľba „Zmeniť umiestnenie" v nastaveniach zmizla spolu so zámkom proti súčasnému prístupu z viacerých počítačov. Serverová inštancia má jedno pevné umiestnenie (`/data`) a je jediným zdrojom údajov, takže obe veci stratili zmysel.
- **Priebeh spracovania dokladov** — pri hromadnom spracovaní dokladov z priečinka sa už nezobrazuje priebežné hlásenie „spracúvam X z Y"; výsledok sa ukáže až na konci. Hlavnou cestou pre doklady je Paperless.

### Opravené
- **Export z prehliadača nerešpektoval nastavenia knihy** — vytlačená kniha jázd ignorovala skryté stĺpce aj zvolené zoradenie a chýbal v nej úvodný riadok „Prvý záznam" so stavom tachometra na začiatku roka. Export z prehliadača teraz zodpovedá tomu, čo vidíš na obrazovke.
- **Verzia aplikácie sa v prehliadači nezobrazovala** — nastavenia ju ukazovali len v desktopovej aplikácii. Teraz je viditeľná aj vo webovej verzii, takže je zrejmé, ktorý image beží.
- **Ochrana pred starším image sa v serverovej verzii neuplatňovala** — ak databázu upravila novšia verzia aplikácie, staršia ju predtým otvorila a zapisovala do nej. Teraz sa v takom prípade spustí režim len na čítanie a zápis sa odmietne, takže sa návratom na starší image nedá poškodiť kniha jázd.

## [0.43.0] - 2026-08-10

### Pridané
- **Mapa trasy k jazde (zatiaľ len vo webovej verzii)** — pri každom zázname v knihe jázd pribudla ikona špendlíka, ktorá v novej karte otvorí mapu. Aplikácia vygeneruje okružnú trasu z domovskej obce zodpovedajúcu počtu kilometrov daného záznamu a zobrazí ju na mape spolu s cieľovou a skutočnou vzdialenosťou, odchýlkou v percentách a zoznamom zastávok. Tlačidlo „Generovať znova" ponúkne inú trasu — kým mapu neuložíš, nič sa neukladá, takže sa dá skúšať dovtedy, kým trasa nevyzerá dobre. Uloženú mapu možno kedykoľvek odstrániť. Ikona pri zázname ukazuje, či preň už mapa uložená je.
- **Mapy trás sa pridávajú do tlačového exportu ako prílohy** — za tabuľku jázd sa pripojí jedna strana na šírku (A4) pre každú uloženú mapu, s nadpisom „Príloha č. N — záznam č. X", ktorý ju spája s konkrétnym záznamom v tabuľke. Samotná tabuľka jázd sa nemení. Prílohy sa vytlačia z desktopovej aplikácie aj z prehliadača.

## [0.42.0] - 2026-08-10

### Zmenené
- **Zobrazenie citlivých údajov v nastaveniach vyžaduje PIN** — v prehliadači (serverový režim) treba pri každom zobrazení tokenu či API kľúča zadať PIN z premennej prostredia `KNIHA_JAZD_REVEAL_PIN`. Bez nastavenej premennej sa hodnoty zobraziť nedajú. Desktopová aplikácia zobrazuje bez PIN-u — kto sedí pri počítači, je už za všetkými hranicami, ktoré by PIN chránil. Po piatich nesprávnych pokusoch sa zobrazovanie dočasne zablokuje.
- **Gemini API kľúč sa už z aplikácie nevyčítava** — pole sa správa ako tokeny Home Assistanta a Paperless: prázdne s náznakom `********`, pričom prázdne pole znamená „bez zmeny", nie „vymazať".

### Opravené
- **Citlivé údaje boli dostupné komukoľvek v sieti** — nastavenia vracali Gemini kľúč aj tokeny v plnom znení každému, kto vedel osloviť aplikáciu. Obmedzenie na lokálnu sieť platí len pre prehliadače, nie pre priame HTTP volania. Nastavenia už žiadne tajomstvá neposielajú.
- **Návrh tankovania sa neposielal do Home Assistantu zo servera** — odosielanie do `input_text` helpera bolo implementované len v desktopovej aplikácii, takže po prechode na server/Docker (v0.39.0) prestalo fungovať. Server teraz odosiela návrh rovnako ako desktop.

## [0.41.0] - 2026-08-10

### Pridané
- **V nastaveniach je vidieť, čo je spravované premennými prostredia** — polia nastavené cez premenné prostredia (Gemini kľúč, Home Assistant, Paperless) sú neaktívne a označené menom premennej, takže je jasné, čo sa dá zmeniť v aplikácii a čo v konfigurácii nasadenia. Ikona oka pri takomto poli zobrazí skutočnú hodnotu z premennej prostredia. Stav pripojenia k Home Assistantu aj Paperless sa naďalej zobrazuje.

### Opravené
- **Úprava tokenu hlásila chybu o URL** — ak bola cez premennú prostredia nastavená len adresa (napr. `HA_URL`), aplikácia pri uložení tokenu poslala aj adresu a uloženie skončilo chybou. Polia spravované premennými sa už neposielajú, takže zvyšné sa dajú normálne upraviť.
- **Priečinok s dokladmi sa nedal nastaviť v prehliadači** — jediná možnosť bolo tlačidlo otvárajúce natívny dialóg, ktorý v prehliadači nefunguje. V serverovom režime je teraz cesta k priečinku (na serveri) obyčajné textové pole.

## [0.40.1] - 2026-08-07

### Opravené
- **„Otvoriť v Paperless" v prehliadači/serverovom režime nič nespravilo** — tlačidlo používalo desktopový Tauri plugin, ktorý v prehliadači neexistuje. Dokument sa teraz otvorí v novej karte. Rovnako opravený aj odkaz na changelog v Nastaveniach.

## [0.40.0] - 2026-08-07

### Pridané
- **Konfigurácia servera/Dockeru cez premenné prostredia** — API kľúče a integrácie (Gemini, Home Assistant, Paperless) možno nastaviť premennými prostredia. Premenná prostredia má prednosť pred `local.settings.json` a v takom prípade nie je príslušné pole v nastaveniach možné prepísať cez UI.

## [0.39.0] - 2026-08-07

### Pridané
- **Obnova zálohy je dostupná aj v prehliadači/serverovom režime** — dosiaľ bola len v desktopovej aplikácii. Po obnove sa stránka v prehliadači automaticky znovu načíta.
- **Oficiálny Docker image** `ghcr.io/mcsdodo/kniha-jazd-web` sa pri každom vydaní publikuje na ghcr.io.

## [0.38.2] - 2026-07-16

### Opravené
- **Vydanie 0.38.1 sa nikdy nezostavilo do inštalátora** kvôli zlyhaniu testovacej CI infraštruktúry (nie chyba v aplikácii), takže inštalátor 0.38.1 nebol nikdy publikovaný. Verzia 0.38.2 prináša presne tie isté opravy ako 0.38.1 v riadne zostavenom a publikovanom vydaní. Oproti 0.38.1 nie sú žiadne zmeny v správaní aplikácie.

## [0.38.1] - 2026-07-15

### Opravené
- **Dve zálohy v tej istej sekunde už nezlyhajú** — `VACUUM INTO` odmieta zapísať cez existujúci súbor, takže druhá záloha s rovnakým názvom (časová pečiatka na sekundy) končila chybou „output file already exists". Existujúci súbor sa teraz pred zálohou nahradí, rovnako ako pri pôvodnom kopírovaní.

## [0.38.0] - 2026-07-15

### Pridané
- **K jednej jazde možno priradiť viac dokladov** — jeden doklad o tankovaní + ľubovoľný počet dokladov k iným nákladom (parkovanie, umytie, diaľnica…). Suma dokladu k iným nákladom sa pri priradení automaticky pripočíta k jazde a pri odobratí presne odpočíta (počíta sa v centoch, žiadne desatinné odchýlky). Ak je suma na jazde už ručne vyplnená a zhoduje sa s dokladom, doklad sa iba priloží bez opätovného pripočítania.
- **Upozornenia na chýbajúce doklady sú oddelené pre palivo a iné náklady** — stĺpec paliva upozorňuje na chýbajúci doklad o tankovaní, stĺpec iných nákladov na chýbajúci doklad k iným nákladom.
- **Nové upozornenie na nesúlad súm** — ak suma iných nákladov na jazde nesedí so súčtom priradených dokladov (napr. po ručnej úprave), v mriežke sa zobrazí ⚠ s oboma sumami. Ručná úprava zostáva vždy povolená.
- **Automatická bezpečnostná záloha pred migráciou databázy** — pri prvom štarte novej verzie sa pred úpravou schémy vytvorí kópia databázy v priečinku `backups` (`kniha-jazd-backup-…-pre-migration-v{verzia}.db`). Ak sa záloha nepodarí, aplikácia sa napriek tomu spustí (záloha je poistka, nie podmienka).

### Zmenené
- **Existujúce priradenia dokladov zostávajú po aktualizácii zachované** — pri starších Paperless priradeniach bez lokálne známej sumy sa kontrola súčtu nevyhodnocuje, takže po aktualizácii sa nezobrazia falošné varovania.
- **Známy okrajový prípad migrácie:** starším Paperless priradeniam typ dokladu (palivo / iné náklady) doplní odhad — „palivo", ak jazda má tankovanie a nemá priradený lokálny doklad o tankovaní, inak „iné náklady". Ak mala jazda s tankovaním priradený doklad k **iným nákladom** (napr. parkovanie) a doklad o tankovaní priradený nebol, tento doklad sa po aktualizácii zobrazí ako doklad o tankovaní. Oprava je jednoduchá: doklad odobrať a priradiť znova so správnym typom.
- **Rozdiel tachometra zobrazuje zrozumiteľný popis namiesto +/− predpony** — napr. „367 km viac v appke" alebo „367 km menej v appke", aby bolo hneď jasné, ktorá hodnota je vyššia.
- **Zálohy sa vytvárajú cez SQLite `VACUUM INTO` namiesto kopírovania súboru** — záloha je konzistentný snímok databázy aj vtedy, keď sa aplikácia práve používa.

### Opravené
- **Webový server v produkčnej zostave vracal 404 na všetkých stránkach** — SvelteKit rozhranie sa teraz správne pribalí do inštalátora a server ho nájde na disku. Oprava sa týka režimu `--headless` aj prepínača Nastavenia → Server.
- **Vytvorenie zálohy zlyhávalo v režime len na čítanie** — záloha databázu iba číta, takže funguje aj na počítači, ktorý pri zdieľanej databáze (multi-PC) ešte nemá nainštalovanú novú verziu. Aktualizácia aplikácie tak už nezlyhá na kroku „Záloha". Obnova a mazanie záloh zostávajú v režime len na čítanie zablokované.

## [0.37.0] - 2026-05-21

### Zmenené
- **Poradie jázd je teraz odvodené čisto z `start_datetime`** — manuálne preusporiadanie bolo odstránené. Nové jazdy sa automaticky zobrazia na správnej chronologickej pozícii podľa svojho dátumu a času. Jediný spôsob, ako zmeniť poradie jazdy, je upraviť jej dátum/čas.

### Opravené
- **„Varovanie o dátume" (červené riadky) sa už pri jazdách pridaných cez tlačidlo „+" mimo chronologického poradia nezobrazuje.** Pôvodný stĺpec `sort_order` bol odstránený, takže odchýlka medzi zobrazením a výpočtom je štrukturálne nemožná.

### Odstránené
- Prepínač manuálneho režimu zoraďovania v zozname jázd.
- Šípky hore/dole na preusporiadanie jednotlivých riadkov.
- Tauri príkaz `reorder_trip` (po odstránení manuálneho preusporiadania bol nepoužívaný).

## [0.36.0] - 2026-05-05

### Pridané
- **Auto-detekcia vlastných polí Paperless-ngx** - v Nastaveniach → Paperless → Vlastné polia sa zobrazujú **rozbaľovacie zoznamy** naplnené priamo zo zoznamu vlastných polí na tvojom Paperless serveri. Aplikácia pre každý zo svojich troch konceptov (dátum/čas, litre, suma) ponúka len kompatibilné polia podľa typu — string/date pre dátum, float/integer pre litre, float/monetary/integer pre sumu. Tlačidlo „Obnoviť zoznam polí" znovu načíta zoznam, ak si pridal nové pole v Paperless. Sekcia sa skryje, kým nenastavíš URL a token. Predvolené názvy zodpovedajú vlastnej terminológii aplikácie: `receipt_datetime`, `liters`, `total_price_eur`. **Migrácia:** používatelia, ktorých Paperless polia mali pôvodné názvy `litres` / `total_amount`, jednoducho otvoria Settings a vyberú správne pole z rozbaľovacieho zoznamu — netreba si nič pamätať ani prepisovať.

### Zmenené
- **Priradenie Paperless dokladov používa rovnaký inteligentný výber jazdy ako lokálne doklady** - zoznam jázd je zoradený podľa blízkosti dátumu k dokladu, jazdy v rovnakom dni sú zvýraznené, indikátor zhody (✓ matches / ~ matches_date / ⚠ differs) ukazuje stav každej jazdy. Po výbere jazdy sa zobrazí krok výberu typu (palivo / iné náklady) a v prípade nezhody dát aj varovanie s možnosťou potvrdenia. Ak Paperless doklad obsahuje litre + cenu, automaticky sa doplnia do prázdnej jazdy. Predtým Paperless doklady mali plochý zoznam všetkých jázd bez akejkoľvek inteligencie.
- **Prepínač Paperless-ngx v Nastaveniach** - používatelia môžu kedykoľvek prepnúť medzi režimom Paperless a lokálnych dokladov bez straty uloženej URL adresy a tokenu.

### Opravené
- **Stránka Doklady sa príležitostne zobrazovala prázdna** - opravená race condition, pri ktorej sa `onMount` stránky vyvolal skôr, než layout naplnil `activeVehicleStore`, čo spôsobilo načítanie s `null` vozidlom a následné blokovanie ďalšieho načítania. Načítanie presunuté do reaktívneho `$effect`.
- **Dátum a čas Paperless dokladov sa zobrazoval v surovom formáte** - karta dokladu v Paperless režime zobrazovala reťazec ako `2026-04-27T13:24:14` namiesto `27. 04. 2026, 13:24`. Opravené prechodom cez `formatDatetime()`, rovnako ako lokálne doklady.
- **Po priradení Paperless dokladu jazda stále zobrazovala varovanie „chýba doklad"** - kontrola chýbajúcich dokladov pozerala iba do tabuľky `receipts`, takže priradenia cez Paperless (uložené v `paperless_trip_links`) ignorovala. Logika je teraz zdrojovo-neutrálna: jazda je dokumentovaná, ak má Receipt **alebo** Paperless link.

## [0.35.0] - 2026-05-04

### Pridané
- **Integrácia s Paperless-ngx ako alternatívny zdroj dokladov.** Voliteľná funkcia: po nastavení URL a tokenu v Nastaveniach → Paperless stránka Doklady číta faktúry priamo z Paperless-ngx (filtruje podľa tagov `fuel` a `car`) namiesto lokálneho OCR skenovania. Priradenie ku jazdám funguje v oboch režimoch; lokálne doklady a ich existujúce priradenia sa zachovajú nedotknuté po vypnutí Paperlessu. Tlačidlá v Paperless režime: **Otvoriť v Paperless** (otvorí dokument v prehliadači) a **Priradiť k jazde**. Tlačidlá Edit/Reprocess/Remove sú v Paperless režime skryté (Paperless je zdrojom pravdy).

### Zmenené
- **Inteligentné predvyplnenie času je teraz voliteľné (predvolene VYPNUTÉ)** - automatické doplnenie začiatku/konca podľa najnovšej zhodnej trasy (pridané v 0.33.0) sa pri novom riadku už nespúšťa potichu. Funkcia je dostupná v Nastaveniach pod prepínačom „Automaticky vyplniť časy podľa poslednej trasy". Po jej zapnutí sa pri každom doplnení zobrazí krátka správa s tlačidlom „Vrátiť", ktoré obnoví pôvodne napísané časy pre daný riadok.

## [0.34.0] - 2026-04-27

### Pridané
- **Server Mode** - prístup k aplikácii z ľubovoľného prehliadača v lokálnej sieti (telefón, tablet, iný PC)
- Prepínač v Nastaveniach na zapnutie/vypnutie vstavaného HTTP servera
- Automatické spustenie servera pri štarte aplikácie (ak bol predtým zapnutý)
- Automatická CORS ochrana pre prístup len z lokálnej siete
- Skrytie desktopových funkcií v prehliadači (capabilities-based feature gating)
- **Headless režim** - príznak `--headless` (alebo `KNIHA_JAZD_HEADLESS=1`) spustí desktopovú aplikáciu ako server na pozadí bez okna; URL servera sa vypíše na stdout. Vhodné pre vždy-zapnutý PC v domácnosti/kancelárii.
- **Docker nasadenie** - samostatný `web` binárny súbor s [Dockerfile.web](Dockerfile.web) a [docker-compose.web.yml](docker-compose.web.yml) pre nasadenie na Linux server, NAS alebo Raspberry Pi. Konfigurácia cez environment premenné (PORT, KNIHA_JAZD_DATA_DIR, DATABASE_PATH).
- **Korektné ukončenie pri Docker stop / systemd stop** - server reaguje na SIGINT aj SIGTERM bez 10-sekundového čakania pred vynúteným ukončením.

### Zmenené
- **Docker image (`kniha-jazd-web`) zmenšený z ~300 MB na ~80 MB** rozdelením `src-tauri/` na Cargo workspace s tromi crate-mi (`kniha-jazd-core`, `kniha-jazd-desktop`, `kniha-jazd-web`). Headless web binárka už neviaže Tauri/GTK runtime knižnice. Užívateľsky viditeľné výhody: rýchlejší pull a štart Docker kontajnera, menšia spotreba pamäte na serveri/NASe. Žiadne zmeny v správaní desktopovej aplikácie.
- **Mazanie vozidla zmaže aj pamätané trasy** - pri vymazaní vozidla sa teraz odstránia aj jeho položky v tabuľke autocomplete trás. Predtým mazanie zlyhávalo s chybou „FOREIGN KEY constraint failed", ak vozidlo malo aspoň jednu uloženú trasu. Doklady (receipts) priradené vozidlu sa správajú ako predtým — ich vehicle_id sa nastaví na NULL, samotný doklad zostáva v databáze.
- **Home Assistant - menej zbytočného logovania** - testovanie HA pripojenia bez nastavenej URL/tokenu sa správa ticho (vráti "neaktívne" namiesto chyby). Ladiace `[HA test]`, `[HA ODO]` a `[HA push]` hlásenia odstránené z produkčného logu.

### Opravené
- **Súčet kilometrov v hlavičke** sa zaokrúhľuje na 1 desatinné miesto. Predtým sa zobrazoval s 3 desatinami (napr. „7 283,455 km"), čo v slovenskej lokalizácii vyzeralo ako 7 miliónov km kvôli zámene desatinnej čiarky a oddeľovača tisícov.
- **Auto-vyplnenie km z pamätaných trás zaokrúhľuje na celé čísla**. Predtým, ak mala uložená trasa zlomkovú vzdialenosť (napr. 266,455 km z dávnej úpravy), nová jazda na rovnakej trase prevzala presný zlomok a zanášala ho do súčtov. Manuálne úpravy môžu byť stále zlomkové.
- **Server Mode zdieľa jedno spojenie s databázou** so desktopovou aplikáciou — predchádza potenciálnym chybám `SQLITE_BUSY` pri súbežnom prístupe
- **Server Mode: doplnené 3 chýbajúce príkazy pre nastavenia potvrdení** (receipts) v RPC dispečeri
- **Export funguje v režime prehliadača** — súbor sa otvorí v novej karte namiesto zlyhania s chybou „Unknown command"

## [0.33.0] - 2026-04-16

### Pridané
- **Inteligentné predvyplnenie času pri novej jazde** - pri zadaní známej kombinácie štart/cieľ na novom riadku sa časy začiatku a konca automaticky predvyplnia podľa najnovšej zhodnej jazdy, s drobným náhodným posunom (±15 minút na začiatku, ±15 % trvania), aby záznamy nevyzerali strojovo identicky. Pri úpravách existujúcich riadkov sa logika nepoužije.

### Zmenené
- **Automatická korekcia ODO pod predošlú hodnotu** - ak používateľ zadá ODO menšie než hodnota predchádzajúceho riadku, pole sa po opustení (blur/Enter) automaticky nastaví na `predchádzajúce ODO + 1`. Zabraňuje preklepom, ktoré rozbíjajú reťazec spotreby.

### Opravené
- **KM sa správne počíta pri zadávaní ODO na novom riadku** - pri písaní ODO znak po znaku na novom riadku sa pole KM už neplní hodnotou približne rovnou predošlému ODO. KM sa teraz počíta priamo z `aktuálne ODO − predchádzajúce ODO` bez kumulatívnej delta-matematiky.
- **Ochrana proti zobrazeniu ODO v poli KM pri vozidle bez nastaveného počiatočného ODO** - ak `previousOdometer` je 0 (chýba počiatočné ODO na vozidle) alebo by vypočítaná vzdialenosť presiahla 9999 km, KM sa automaticky neplní — používateľ musí zadať vzdialenosť explicitne. Zabraňuje tomu, aby „aktuálne ODO" vyzeralo ako najazdené kilometre.
- **Ignorovanie poškodených trás pri automatickom predvyplnení KM** - ak je v tabuľke `routes` uložená absurdne veľká vzdialenosť (> 9999 km) z predchádzajúcej chybnej jazdy, predvyplnenie KM sa preskočí. Zabraňuje tomu, aby sa stará poškodená hodnota opakovane dostala do nových riadkov.

## [0.32.3] - 2026-03-25

### Opravené
- **Rozlíšenie presnej a dátumovej zhody pri priraďovaní dokladov** - pri výbere jazdy pre doklad sa teraz rozlišuje „zodpovedá dokladu" (čas dokladu spadá do rozsahu jazdy) a „rovnaký dátum" (len rovnaký deň, čas mimo rozsahu). Predtým sa všetky jazdy v rovnaký deň zobrazovali ako presná zhoda.

### Zmenené
- **Širší modál priraďovania dokladov** - zväčšený z 500px na 750px pre lepšiu čitateľnosť dlhších trás

## [0.32.2] - 2026-03-04

### Opravené
- **Oprava korupcie ODO pri úprave jázd** - opravena chyba, pri ktorej prepočet zastaraných dát a kruhová závislosť pri zoradení spôsobovali nesprávne hodnoty odometra po uložení upravenej jazdy

## [0.32.1] - 2026-02-24

### Opravené
- **Zobrazenie rozdielu reálneho ODO** - pri zápornom rozdiele sa zobrazovalo `(+-266 km)` namiesto `(-266 km)`

## [0.32.0] - 2026-02-21

### Zmenené
- **Návrh tankovania v HA používa input_text helper namiesto senzora** - hodnota prežije reštart Home Assistant aj keď aplikácia nebola medzitým spustená
  - Zmena API volania z `POST /api/states/` na `POST /api/services/input_text/set_value`
  - Keď nie je návrh tankovania, zobrazí sa "Plná nádrž" namiesto prázdneho textu
  - Potrebné vytvoriť `input_text` helper v HA (Nastavenia → Zariadenia → Helpery → Text)

## [0.31.1] - 2026-02-17

### Opravené
- **Indikátor zhody dátumu pri priradení dokladu** - pri priradení dokladu k jazde bez paliva sa teraz zobrazuje zelený ✓ ak sa dátum/čas dokladu zhoduje s jazdou

## [0.31.0] - 2026-02-12

### Pridané
- **Zobrazenie reálnej hladiny paliva z Home Assistant** - vedľa vypočítaného zostatku paliva v informáciách o vozidle sa zobrazuje aktuálna hladina z HA senzora
  - Nové pole `Senzor hladiny paliva (%)` v nastaveniach vozidla
  - Zobrazenie na riadku zostatku vo formáte: "45.3 L (7.9 L)" žltou farbou s tooltipom

## [0.30.0] - 2026-02-12

### Pridané
- **Odosielanie návrhu tankovania do Home Assistant** - pri výpočte návrhu tankovania sa automaticky aktualizuje senzor v HA
  - Nové pole `Senzor návrhu tankovania` v nastaveniach vozidla (vedľa ODO senzora)
  - Formát stavu: "20.39 L → 5.66 l/100km" alebo prázdny reťazec keď nie je návrh
  - Odosielanie prebieha na pozadí pri každom načítaní tabuľky jázd

## [0.29.2] - 2026-02-04

### Opravené
- **Úprava EUR sumy na doklade** - opravená chyba kedy zmena pôvodnej sumy prepísala manuálne zadanú EUR hodnotu
- **Počty v badge filtroch** - "Nepriradené" a "Na kontrolu" počty teraz správne rešpektujú filter typu dokladu (Tankovanie/Iné)
- **Overovanie dokladov bez dátumu** - doklady bez rozparsovaného dátumu sa teraz správne zobrazujú v overení podľa roku priečinka

## [0.29.1] - 2026-02-04

### Pridané
- **Tooltip pre cudziu menu** - na dokladoch v cudzej mene (CZK, HUF, PLN) sa na hover zobrazuje "Cudzia mena – zadajte EUR hodnotu"
- **Štítok "Na kontrolu"** - priradené doklady, ktoré potrebujú kontrolu, teraz zobrazujú tento štítok

### Opravené
- **Tooltip pri priraďovaní dokladu** - pri nesúlade typu "čas mimo jazdy" sa teraz na hover zobrazuje detail s časmi (predtým len pre dátumové nezhody)
- **Úprava ceny dokladu** - opravená chyba "trailing input" pri ukladaní dokladu keď sa menila len cena (problém s duplicitným pridávaním sekúnd k dátumu)
- **Filter "Na kontrolu"** - opravené zobrazovanie priradených dokladov, ktoré potrebujú kontrolu (napr. CZK doklad bez EUR konverzie)

## [0.29.0] - 2026-02-04

### Zmenené
- **Rozdelenie dokladov na sekcie** - stránka Doklady teraz zobrazuje dve sekcie:
  - 🔴 **Nepriradené** - doklady čakajúce na priradenie k jazde
  - 🟢 **Priradené** - doklady už prepojené s jazdou
- **Terminológia dokladov** - zmenené z "Overený/Neoverený" na "Priradený/Nepriradený" pre lepšiu zrozumiteľnosť
- **Zjednodušená logika overovania** - doklad je "priradený" ak má nastavenú jazdu (trip_id), bez zložitého porovnávania údajov

### Pridané
- **Explicitný výber typu priradenia dokladu** - pri priraďovaní dokladu k jazde si používateľ vyberie typ:
  - **PALIVO (PHM)** - doklad pre tankovanie
  - **INÉ NÁKLADY** - doklad pre parkovanie, mýto, umytie auta, atď.
  - Pri nesúlade údajov sa zobrazí dialóg s možnosťou potvrdiť priradenie (pre oba typy dokladov)
- **Farebné indikátory dokladov v tabuľke jázd** - trojuholníkové varovanie vedľa stĺpca paliva/nákladov:
  - 🔴 Červená - chýba doklad (jazda má náklady ale žiadny priradený doklad)
  - 🟡 Žltá - nesúlad údajov (doklad priradený ale údaje nesedia)
  - Potvrdený nesúlad nezobrazuje žiadny indikátor (používateľ už skontroloval)
- **Štítky typu priradenia na dokladoch** - priradené doklady zobrazujú štítok PALIVO alebo INÉ
- **Klikateľné štítky stavu dokladu** - štítky na priradených dokladoch sú teraz interaktívne:
  - Klik na "Priradený" → zruší priradenie dokladu k jazde
  - Klik na "✓ Potvrdené" → vráti nezhodu späť na nepotvrdený stav (doklad zostáva priradený)
- **Validácia dátumu/času dokladu** - varovanie (červená hviezdička) keď dátum/čas dokladu nespadá do časového rozpätia jazdy
  - Doklady teraz uchovávajú plný dátum a čas (nie len dátum)
  - OCR extrahovanie času z blokov (ak je dostupný)
  - Bloky bez rozpoznaného času vyžadujú manuálnu kontrolu
  - Vstup pre úpravu dokladu zmenený na datetime-local

### Zlepšené
- **Rozlíšenie typu nezhody dátumu/času** - systém teraz rozlišuje medzi nezhodu dátumu (iný deň) a nezhodu času (rovnaký deň, ale mimo časového rozsahu jazdy):
  - "iný dátum" - doklad z iného dňa ako jazda
  - "čas mimo jazdy" - doklad z rovnakého dňa, ale čas nespadá do rozpätia jazdy
- **Indikátor zhody pre doklady iných nákladov** - pri priraďovaní dokladu typu "Iné náklady" sa teraz zobrazuje "✓ zodpovedá dokladu" ak cena a čas súhlasia s jazdou (predtým len pre palivové doklady)
- **Detailné informácie o nezhode pri priraďovaní** - pri nezhode dokladu s jazdou sa na hover zobrazí tooltip s konkrétnymi hodnotami (napr. "Čas dokladu 12:30 – jazda 14:00–14:15")
- **Presnejšie hlásenie nezhody dokladu** - keď sa dátum zhoduje ale čas nesedí, zobrazí sa "Čas 07:30 – jazda je 08:00–17:00" namiesto mätúceho "Dátum 27.1. – jazda je 27.1."
- **Tlačidlo "Znovu spracovať" dostupné pre všetky doklady** - predtým bolo dostupné len pre nepriradené doklady, teraz je možné znovu spustiť OCR aj na priradených dokladoch
- **Vizuálne odlíšenie nepriradených dokladov** - nepriradené doklady majú červený ľavý okraj a tmavšie pozadie pre lepšiu prehľadnosť
- **Varovanie dátumu/času pod jazdou** - varovanie o nesúlade času sa zobrazuje na novom riadku pod informáciou o jazde s vysvetľujúcim textom
- **Regionálny formát dátumu a času jazdy** - priradené jazdy zobrazujú dátum a časový rozsah v slovenskom formáte (napr. "22.1. 15:00–17:00")
- **Zjednotené varovanie nezhody** - všetky varovania (priradené aj nepriradené doklady) používajú rovnaký štýl s trojuholníkom ⚠, zobrazené pod detailmi dokladu

### Opravené
- **Chyba pri zmene dátumu dokladu** - opravená chyba "premature end of input" pri úprave dokladu s časom 00:00 (polnoc)
- **Počet varovaní v legende tabuľky jázd** - počítadlo "dátum/čas dokladu mimo jazdy" teraz nezahŕňa potvrdené nezhody (rovnaká logika ako pri jednotlivých riadkoch)
- **Priradenie dokladu k jazde s existujúcimi nákladmi** - doklad typu "Iné náklady" je teraz možné priradiť aj k jazde, ktorá už má vyplnené iné náklady (predtým bola chyba "Jazda už má iné náklady")
- **Indikátor varovania dátumu/času** - zmenené z hviezdičky (*) na výstražný trojuholník (⚠) pre lepšiu viditeľnosť
- **Ukladanie úprav dokladu** - opravená chyba "premature end of input" pri úprave dátumu/času dokladu (datetime-local formát teraz správne prevádza sekundy)
- **Varovanie dátumu/času pre iné náklady** - výstražný trojuholník sa teraz zobrazuje aj v stĺpci "Iné" pre doklady iných nákladov (nielen pre palivové doklady)
- **Varovanie dátumu/času na stránke Doklady** - pri priradených dokladoch sa teraz zobrazuje ⚠ ak dátum/čas dokladu nespadá do časového rozpätia jazdy

## [0.28.2] - 2026-01-31

### Opravené
- **Zobrazenie verzie pri aktualizácii** - aktuálna verzia sa teraz zobrazuje správne (napr. "0.27.2 → 0.28.2" namiesto "→ 0.28.2")
- **Duplicitný changelog v aktualizačnom modáli** - changelog sa už nezobrazuje dvakrát pri aktualizácii cez viacero verzií

## [0.28.1] - 2026-01-31

### Opravené
- **Export "Prvý záznam" štýl** - syntetický riadok "Prvý záznam" má teraz v HTML exporte rovnaký štýl ako riadky konca mesiaca (svetlomodrý, kurzíva, bez čísla jazdy)

## [0.28.0] - 2026-01-30

### Pridané
- **Zákonná zhoda pre knihu jázd (od 1.1.2026)** - nové stĺpce podľa zákona:
  - **Poradové číslo (§4a)** - automatické číslovanie jázd (1, 2, 3...) v chronologickom poradí
  - **Čas ukončenia (§4c)** - nový vstup pre čas skončenia jazdy (vedľa času začiatku)
  - **Meno vodiča (§4b)** - zobrazuje sa z nastavení vozidla v každom riadku
  - **Km pred jazdou (§4f)** - automaticky odvodený z predchádzajúcej jazdy
  - Všetky nové stĺpce sú voliteľne skrývateľné cez ikonu oka
  - Zahrnuté v HTML exporte

### Zmenené
- **Zlúčené vstupy dátumu a času** - namiesto samostatných polí pre dátum a čas je teraz jeden datetime picker pre začiatok a jeden pre koniec jazdy
  - Pri novej jazde sa čas konca automaticky nastaví na rovnaký ako začiatok
  - Zobrazenie vo formáte DD.MM. HH:MM (rok je v dropdown výbere)
  - HTML export zobrazuje rovnaký formát (Začiatok / Koniec namiesto Dátum / Čas od / Čas do)
  - Prepínač "Koniec" v menu stĺpcov skrýva len čas konca (začiatok je vždy viditeľný)
- **Umelé riadky konca mesiaca** - zobrazujú sa vždy pre uzavreté mesiace (stav ODO a paliva na konci obdobia)

### Opravené
- **Umelé riadky december** - riadky konca mesiaca pre december sa teraz zobrazujú v minulých rokoch (2025 a staršie)
- **Export "Prvý záznam"** - zostatok paliva zobrazuje správnu hodnotu (prenášanú z predchádzajúceho roka alebo plnú nádrž) namiesto 0
- **Triedenie jázd** - konzistentné triedenie (najnovšie hore) vo všetkých rokoch
- **Export čísla jazdy** - stĺpec # v exporte zobrazuje správne poradové čísla (nie 0)
- **Výber stĺpcov** - odstránené nefunkčné prepínače "Čas od"/"Čas do", nahradené jedným "Čas (od/do)"

## [0.27.2] - 2026-01-28

### Zmenené
- **HTML export** - exportuje len viditeľné stĺpce (skryté stĺpce cez ikonu oka sa nezobrazia v exporte)

## [0.27.1] - 2026-01-28

### Opravené
- **HTML export** - natankované palivo sa zobrazuje s 2 desatinnými miestami (rovnako ako v aplikácii)

## [0.27.0] - 2026-01-28

### Pridané
- **Agregovaný changelog pri aktualizácii** - pri aktualizácii cez viacero verzií sa zobrazí kompletný zoznam zmien
  - Automatické stiahnutie CHANGELOG.md z GitHub
  - Zobrazenie všetkých verzií medzi aktuálnou a cieľovou
  - Formátovaný markdown (nadpisy, zoznamy, tučné písmo)
  - Kliknuteľné verzie odkazujú na GitHub releases (otvára sa v prehliadači)

## [0.26.1] - 2026-01-27

### Zmenené
- **Prepínač dátumu** - zjednotený vzhľad s tlačidlom "Nový záznam" (rovnaké farby a štýl)

## [0.26.0] - 2026-01-27

### Pridané
- **Home Assistant integrácia** - zobrazenie reálneho stavu ODO z Home Assistant v hlavičke
  - Nastavenie HA servera a API tokenu v Nastaveniach → Home Assistant
  - Indikátor stavu pripojenia (Pripojené/Nepripojené)
  - Pre každé vozidlo možnosť nastaviť entity ID senzora odometra
  - Zobrazenie aktuálneho ODO z HA v štatistikách vozidla
  - Delta od poslednej zaznamenanej jazdy (+X km)
  - Varovanie ak delta >= 50 km (potenciálne zabudnuté jazdy)
  - Zobrazenie reálneho ODO aj v zozname vozidiel v Nastaveniach
  - Cache s automatickou obnovou každých 5 minút

### Zmenené
- **Vylepšený vzhľad hlavičky vozidla** - jednotný štýl "názov hore, hodnota dole"
  - Statické info vozidla (názov, ŠPZ, nádrž) ako prvý riadok
  - Dynamické štatistiky (km, PHM, spotreba) ako druhý riadok
  - Reálne ODO z Home Assistant zahrnuté v štatistikách

### Opravené
- **Priraďovanie dokladov** - tankovací doklad priradený k jazde bez PHM teraz správne vyplní polia paliva (nie "iné náklady")

## [0.25.0] - 2026-01-27

### Pridané
- **Čas odchodu v záznamoch jázd** - nový stĺpec "Čas" vedľa dátumu
  - Voliteľný čas odchodu vo formáte HH:MM
  - Predvolená hodnota 00:00 ak nie je zadaný
  - Zahrnutý v HTML exporte
- **Skrývateľné stĺpce v tabuľke jázd** - možnosť skryť nepotrebné stĺpce
  - Ikona oka v hlavičke tabuľky (vedľa prepínača dátumu)
  - Skrytie/zobrazenie: Čas, Spotrebované (l), Zostatok (l), Iné (€), Iné poznámka
  - Nastavenie sa ukladá a zachováva po reštarte
  - Export vždy obsahuje všetky stĺpce bez ohľadu na viditeľnosť

### Opravené
- **Šírky stĺpcov pri skrytí** - stĺpce si zachovávajú správne šírky aj keď sú niektoré skryté

## [0.24.0] - 2026-01-26

### Pridané
- **Prepínač predvyplnenia dátumu pre nové záznamy** - vedľa tlačidla "Nový záznam" v tabuľke jázd
  - "+1 deň" mód: predvyplní dátum poslednej jazdy + 1 deň (pre dávkové zadávanie)
  - "Dnes" mód: predvyplní dnešný dátum (pre denné zadávanie)
  - Nastavenie sa ukladá a zachováva aj po reštarte aplikácie

## [0.23.0] - 2026-01-26

### Pridané
- **Návrh tankovania v legende tabuľky jázd** - zobrazuje odporúčané tankovanie keď existuje otvorené obdobie
  - Zobrazuje litre a výslednú spotrebu: "Návrh tankovania: 38 L → 5.78 l/100km"
  - Zelená farba signalizuje pozitívnu akciu
  - Magic fill tlačidlo používa predpočítané hodnoty (bez volania backendu)
  - Hodnoty sa prepočítavajú pri každom načítaní dát

## [0.22.0] - 2026-01-26

### Pridané
- **Nový stĺpec "Spotr. (L)" v tabuľke jázd** - zobrazuje spotrebu paliva pre každú jazdu v litroch
  - Výpočet: km × spotreba / 100
  - Používa spotrebu z uzavretého obdobia tankovania alebo TP hodnotu ak obdobie nie je ešte uzavreté
  - Živý náhľad pri editácii jazdy (s ~ prefixom)
  - Zahrnutý aj v HTML exporte

## [0.21.1] - 2026-01-25

### Opravené
- **Magic fill pri editácii jazdy v strede obdobia** - oprava výpočtu litrov keď sa edituje jazda, ktorá nie je posledná v otvorenom období tankovania

## [0.21.0] - 2026-01-25

### Pridané
- **Tlačidlo "Magic fill" pre automatické doplnenie PHM** - nové tlačidlo s ikonou čarovnej paličky pri editácii jazdy
  - Automaticky vypočíta litre paliva pre dosiahnutie 105-120% spotreby podľa TP
  - Zohľadňuje celé obdobie od posledného plného tankovania
  - Nastaví príznak "Plná" pre správny výpočet spotreby
- **Ikony namiesto textových tlačidiel** - modernejší vzhľad pri editácii jazdy
  - Uložiť: ikona fajky (zelená pri hover)
  - Zrušiť: ikona X (oranžová pri hover)

## [0.20.0] - 2026-01-24

### Pridané
- **Automatická záloha pred aktualizáciou** - databáza sa automaticky zálohuje pred stiahnutím novej verzie
  - Záloha je vytvorená s označením verzie (napr. "pred v0.20.0")
  - Pri zlyhaní zálohy sa zobrazí dialóg s možnosťou pokračovať alebo zrušiť
  - V zozname záloh sa zobrazuje štítok "pred vX.X.X" pre automatické zálohy
- **Nastavenia čistenia záloh** - automatické mazanie starých záloh pred aktualizáciou
  - Nové nastavenie v časti Zálohy: "Ponechať iba posledných X automatických záloh"
  - Náhľad koľko záloh sa vymaže a koľko miesta sa uvoľní
  - Tlačidlo "Vyčistiť teraz" pre okamžité vymazanie
  - Manuálne zálohy nie sú nikdy automaticky vymazané

### Opravené
- **Priradenie dokladu s inou cenou k jazde** - oprava chyby kedy priradenie dokladu (napr. diaľničná známka) prepísalo uložené other_costs späť na null
- **Zálohy pri vlastnom umiestnení databázy** - zálohy sa teraz správne ukladajú vedľa databázy aj pri použití vlastnej cesty (napr. Google Drive)

## [0.19.1] - 2026-01-22

### Opravené
- **Zobrazenie istoty OCR pre staršie doklady** - oprava "Neznáma istota" pre doklady z roku 2025 a skôr
  - Migrácia existujúcich dokladov na správny formát JSON
  - Doklady teraz správne zobrazujú pôvodnú istotu (Vysoká/Stredná/Nízka)

## [0.19.0] - 2026-01-21

### Pridané
- **Podpora viacerých mien pre doklady** - rozpoznávanie dokladov v EUR, CZK, HUF, PLN
  - Automatické rozpoznanie meny cez Gemini OCR (€, Kč, Ft, zł)
  - EUR doklady: automaticky vyplnená suma v EUR
  - Cudzie meny: doklad vyžaduje manuálnu konverziu na EUR (stav "Na kontrolu")
  - Zobrazenie pôvodnej sumy s konverziou: "100 CZK → 3,95 €"
- **Editovanie dokladov** - nový modál pre úpravu údajov dokladu
  - Úprava dátumu, litrov, pôvodnej sumy a meny
  - Zadanie sumy v EUR pre cudzie meny
  - Úprava názvu čerpacej stanice / predajcu

## [0.18.0] - 2026-01-21

### Pridané
- **Priradenie dokladu k jazde s existujúcimi údajmi o tankovaní** - doklad je možné priradiť ako dokumentáciu
  - Ak doklad obsahuje zhodné údaje (dátum, litre ±0.01, cena ±0.01), je pridelenie povolené
  - Zhodné jazdy sú zvýraznené zelenou farbou s ikonou ✓ "zodpovedá dokladu"
  - Jazdy s rozdielnymi údajmi zostávajú zablokované
- **Zobrazenie dôvodu neoverenia dokladu** - pri neoverených dokladoch sa zobrazuje konkrétny dôvod
  - "Dátum 20.1. – jazda je 19.1." pri nezhode dátumu
  - "63.68 L – jazda má 50.0 L" pri nezhode litrov
  - "91.32 € – jazda má 85.0 €" pri nezhode ceny
  - "Chýbajú údaje na doklade" ak OCR nerozpoznalo údaje
  - "Žiadna jazda s tankovaním" ak neexistuje zodpovedajúca jazda

### Zmenené
- **Zobrazenie dôvodu nezhody pri priraďovaní dokladu** - prehľadnejšia informácia prečo nie je možné priradiť
  - Namiesto "už má: X L" sa zobrazuje konkrétny rozdiel: "iný dátum", "iné litre", "iná cena"
  - Kombinované dôvody pre viacero rozdielov (napr. "iný dátum a cena")

### Opravené
- **Prepočet kilometrov pri vkladaní jazdy medzi existujúce** - oprava nesprávneho výpočtu ODO
  - Pri vložení jazdy "medzi" existujúce sa ODO prepočíta správne
  - Opravené aj pri presúvaní jázd (šípky hore/dole)
- **Kontrola prekročenia limitu podľa jednotlivých období** - oprava logiky varovania
  - Varovanie sa zobrazí ak KTORÉKOĽVEK obdobie tankovania prekročí 120% TP
  - Predtým sa kontroloval len celkový priemer (mohol byť OK aj keď jedno obdobie bolo prekročené)
  - Zobrazená odchýlka teraz ukazuje najhoršie obdobie, nie priemer

## [0.17.3] - 2026-01-17

### Pridané
- **Skript pre testovacie releasy** (`scripts/test-release.ps1`) - automatizácia lokálneho testovania aktualizácií
  - Dočasne zvýši verziu (napr. 0.17.2 → 0.18.0), zostaví release, skopíruje do `_test-releases/`
  - Po zostavení automaticky vráti verziu späť
  - Aktualizuje `latest.json` pre mock update server
  - Podpora parametra `-BumpType` (minor/patch)

### Zmenené
- **Zjednodušené UI pre aktualizácie** - prehľadnejšie ovládanie v Nastaveniach
  - Kliknuteľný prechod verzií (0.17.2 → 0.18.0) otvorí modál aktualizácie
  - Tlačidlo mení text: "Skontrolovať aktualizácie" / "Aktualizovať" podľa stavu
  - Odstránené duplicitné tlačidlo "Aktualizovať" z riadku verzie

## [0.17.2] - 2026-01-17

### Zmenené
- **Automatické ukladanie nastavení** - všetky nastavenia sa ukladajú automaticky pri zmene
  - Odstránené tlačidlá "Uložiť" zo sekcií Firemné údaje a Skenovanie dokladov
  - Ukladanie s oneskorením 800ms počas písania (debounce)
  - Okamžité uloženie pri opustení poľa (blur)
  - Toast notifikácia po úspešnom uložení
- **Vylepšený modál pre presun databázy** - dizajn zodpovedajúci modálu aktualizácií
  - Žltý varovný box s ikonou pre upozornenie na reštart
  - Indikátor priebehu počas presunu
  - Cesta v monospace fonte v štylizovanom boxe
- **Prepracované zobrazenie verzie** - jednotný dizajn s ostatnými nastaveniami
  - Stavové ikony: ✓ (aktuálna), ! (chyba), ⟳ (kontrolujem)
  - Pri dostupnej aktualizácii zobrazenie prechodu verzií (0.17.2 → 0.17.3)
  - Odkaz "Zobraziť zmeny" otvára CHANGELOG na GitHub
  - Tlačidlo "Aktualizovať" priamo v riadku keď je dostupná aktualizácia
  - Tooltip texty pre prístupnosť

## [0.17.1] - 2026-01-17

### Pridané
- **Editovateľné nastavenia dokladov** - konfigurácia priamo v UI namiesto manuálnej editácie JSON
  - Nová sekcia "Skenovanie dokladov" v Nastaveniach
  - Vstup pre Gemini API kľúč s možnosťou zobraziť/skryť (password toggle)
  - Výber priečinka s dokladmi cez systémový dialóg
  - Tlačidlo uložiť s toast notifikáciou
  - Podpora URL kotvy pre priame navigovanie (#receipt-scanning)
- **Zjednodušené upozornenie na Dokladoch** - prehľadnejšie keď nie je nakonfigurované
  - Varovná ikona s titulkom
  - Zoznam požiadaviek (API kľúč, priečinok)
  - Tlačidlo "Prejsť do nastavení" naviguje priamo na správnu sekciu
- **Sekcia "Umiestnenie databázy" v Nastaveniach** - zobrazenie a správa cesty k databáze
  - Zobrazenie aktuálnej cesty s označením "Vlastná"/"Predvolená"
  - Tlačidlo pre otvorenie priečinka v systémovom správcovi súborov
  - Informácia o možnosti zdieľania cez Google Drive/NAS
- **Presun databázy na vlastnú cestu** - kompletná funkcionalita pre multi-PC použitie
  - Tlačidlo "Zmeniť umiestnenie..." s výberom priečinka
  - Potvrdzovacie okno pred presunom s upozornením na reštart
  - Presun databázy aj priečinka so zálohami
  - Tlačidlo "Obnoviť predvolené" pre návrat do štandardného umiestnenia
  - Automatický reštart aplikácie po presune
- **Banner pre režim len na čítanie** - upozornenie keď databáza obsahuje novšie migrácie
  - Žltý banner pod hlavičkou s ikonou a textom
  - Tlačidlo "Skontrolovať aktualizácie" pre rýchly prístup k aktualizácii

### Zmenené
- **Zjednotený vzhľad nastavení priečinkov a API kľúča** - konzistentný dizajn v sekcii Skenovanie dokladov
  - Priečinok s dokladmi používa rovnaký štýl ako umiestnenie databázy (monospace font)
  - Nahradenie tlačidiel "Vybrať"/"Predvolená cesta" klikateľnými odkazmi "Zmeniť"
  - Ikona oka priamo vo vstupe pre API kľúč (namiesto tlačidla Zobraziť/Skryť)
  - Monospace font pre API kľúč
  - Nové tlačidlo "Zobraziť v Prieskumníkovi" v hlavičke nastavení
  - Odstránené jednotlivé tlačidlá "Otvoriť priečinok" zo sekcií

### Opravené
- **Oprava type mismatch v API typoch** - frontend typy teraz správne používajú camelCase
  - `AppModeInfo.isReadOnly` namiesto `is_read_only`
  - `DbLocationInfo.dbPath` namiesto `db_path`
- **Aktivácia read-only ochrany** - makro `check_read_only!` teraz skutočne použité
  - Pridané do 19 zápisových príkazov (vehicles, trips, settings, backups, receipts)

### Interné
- **Vlastná cesta k databáze (Phase 1)** - backend základ pre multi-PC podporu
  - Nový modul `db_location.rs` s `DbPaths` a lock file mechanizmom
  - `LocalSettings` rozšírený o `custom_db_path` a `save()` metódu
  - Migračná kompatibilita - detekcia neznámych migrácií z novších verzií
  - Závislosť `hostname` pre identifikáciu PC v lock súboroch
- **Správa stavu aplikácie (Phase 2)** - infraštruktúra pre read-only režim
  - Nový modul `app_state.rs` s `AppMode` a `AppState`
  - Makro `check_read_only!` pre ochranu zápisových operácií
- **Príkazy pre databázu (Phase 3)** - nové Tauri commands
  - `get_db_location` - informácie o umiestnení databázy
  - `get_app_mode` - informácie o režime aplikácie
  - `check_target_has_db` - kontrola či cieľový priečinok obsahuje databázu
  - `move_database` - presun databázy na novú cestu
  - `reset_database_location` - návrat do predvoleného umiestnenia
- **Startup flow s podporou vlastnej cesty (Phase 4)** - integrácia do štartu aplikácie
  - Načítanie `LocalSettings` pre zistenie vlastnej cesty
  - Kontrola lock súboru pri štarte (varovanie ak je zamknutá inde)
  - Kontrola migračnej kompatibility (read-only ak neznáme migrácie)
  - Uvoľnenie zámku pri ukončení aplikácie
  - Background heartbeat vlákno - `refresh_lock` každých 30 sekúnd
- **Frontend pre vlastnú cestu (Phase 5)** - UI komponenty a state management
  - Store `appModeStore` pre sledovanie read-only stavu
  - API funkcie `getDbLocation`, `getAppMode`, `checkTargetHasDb`, `moveDatabase`, `resetDatabaseLocation`
  - i18n preklady (SK + EN) pre všetky nové texty
- **Dialog plugin** - pridaný `tauri-plugin-dialog` pre výber priečinkov
- **Integračné testy** - nové testy pre nastavenia dokladov a umiestnenie databázy
  - `receipt-settings.spec.ts` - testy UI a IPC príkazov
- **Dokumentácia (Phase 6)** - aktualizácia CLAUDE.md a tech debt
  - Sekcia "Database Migration Best Practices" s príkladmi
  - Tech debt item pre verziovanie záloh

## [0.17.0] - 2026-01-16

### Pridané
- **Zobraziť zálohu v prieskumníkovi** - nové tlačidlo pri každej zálohe
  - Otvorí priečinok so zálohou a zvýrazní súbor
  - Text tlačidla sa prispôsobí operačnému systému (Windows/macOS/Linux)

## [0.16.1] - 2026-01-15

### Opravené
- **Enter klávesa v editácii jazdy** - opravená race condition pri odoslaní formulára
  - Dropdown autocomplete sa zatváral s 200ms oneskorením po strate fokusu
  - Enter bol ignorovaný ak dropdown ešte existoval v DOM
  - Teraz sa kontroluje aj či má autocomplete input focus

### Interné
- **CI integračné testy** - opravené zlyhávanie buildu kvôli chýbajúcemu podpisovaciemu kľúču
- **Date input v integračných testoch** - opravené nastavovanie dátumu cez WebDriverIO

## [0.16.0] - 2026-01-15

### Pridané
- **Normalizácia lokácií** - automatické čistenie medzier pri ukladaní
  - Odstránenie úvodných a koncových medzier
  - Nahradenie viacerých medzier jednou medzerou
  - Prevencia duplicít ako "Bratislava" vs "Bratislava " (koncová medzera)
  - Aplikované na trasy aj jazdy pri vytváraní a úprave
- **Automatické aktualizácie** - aplikácia kontroluje dostupnosť novej verzie
  - Kontrola pri štarte aplikácie (na pozadí, neblokujúce)
  - Manuálne tlačidlo "Skontrolovať aktualizácie" v Nastaveniach
  - Modálne okno s verziou a poznámkami k vydaniu
  - Tlačidlo "Aktualizovať" stiahne, nainštaluje a reštartuje aplikáciu
  - Tlačidlo "Neskôr" odloží pripomienku do ďalšieho štartu
  - Modrá bodka indikátora pri Nastaveniach ak je aktualizácia dostupná
  - Podpísané aktualizácie pre bezpečnosť (Ed25519)
  - GitHub Releases ako distribučný kanál
  - Checkbox "Automaticky kontrolovať pri štarte" v Nastaveniach
  - Odloženie ("Neskôr") prežije reštart aplikácie
  - Manuálna kontrola vždy zobrazí modál aj po odložení
- **Zobrazenie verzie v Nastaveniach** - sekcia "Aktualizácie" zobrazuje aktuálnu verziu
- **Automatická extrakcia poznámok k vydaniu** - CI workflow extrahuje poznámky z CHANGELOG.md
- **Lokálny testovací server** - `_test-releases/` pre testovanie aktualizácií bez GitHub Releases

### Opravené
- **Klávesové skratky v editácii jazdy** - Enter/Escape teraz fungujú správne vo všetkých prípadoch
  - Enter odošle formulár aj keď je otvorený autocomplete dropdown
  - Enter funguje aj bez focusu na žiadnom poli
  - Zjednodušený handler - jeden globálny listener namiesto viacerých
  - Autocomplete dropdown už neblokuje odoslanie formulára

### Testy
- **Integračné testy pre autocomplete trás** - nový súbor `route-autocomplete.spec.ts`
  - Test automatického vyplnenia KM z naučených trás
  - Test zachovania užívateľom zadanej vzdialenosti
  - Test Enter pre odoslanie (bez focusu)
  - Test Enter s otvoreným autocomplete dropdownom
  - Test Escape pre zrušenie editácie

### Zmenené
- **Synchronizácia verzií** - Cargo.toml aktualizovaný na 0.15.0 (zosúladenie s package.json a tauri.conf.json)

## [0.15.0] - 2026-01-13

### Pridané
- **Oddelenie dev a prod databázy** - vývojová verzia používa samostatnú databázu
  - Nový konfiguračný súbor `tauri.conf.dev.json` s identifikátorom `com.notavailable.kniha-jazd.dev`
  - Príkaz `npm run tauri:dev` spúšťa aplikáciu s odlišným dátovým priečinkom
  - Ochrana produkčných dát pred poškodenením počas vývoja
  - Názov okna "[DEV]" pre jednoznačné rozlíšenie verzií
- **Klávesové skratky pre formulár jázd** - rýchlejšia práca s formulárom
  - ESC zruší úpravu/pridávanie jazdy
  - Enter uloží formulár
  - Globálny handler funguje bez ohľadu na pozíciu kurzora
- **Obojsmerný prepočet KM ↔ ODO** - úprava jedného poľa automaticky aktualizuje druhé
  - Zmena KM prepočíta ODO (existujúce správanie)
  - Zmena ODO teraz prepočíta KM (nové)
  - Delta prístup: zmena ODO o X = zmena KM o X

### Opravené
- **Navigácia Tab v autocomplete** - jeden Tab presunie na ďalšie pole
  - Dropdown návrhy už nezachytávajú focus pri tabovaní
  - ESC zatvorí dropdown a zároveň zruší úpravu (jeden stisk)
- **Chyba pri prvej úprave ODO** - prvá úprava ODO nesprávne prepočítala KM
  - Opravené použitím delta prístupu namiesto absolútneho výpočtu

### Testy
- **Integračné testy pre KM ↔ ODO** - nový súbor `km-odo-bidirectional.spec.ts`
  - Test prepočtu KM pri zmene ODO
  - Test viacnásobných úprav ODO
  - Test prepočtu ODO pri zmene KM

- **Oprava BEV/PHEV integračných testov** - testy teraz používajú správne konvencie
  - Použitie camelCase názvov vlastností (`energyRates` namiesto `energy_rates`) podľa task 30
  - Oprava očakávanej spotreby BEV (12 namiesto 18 kWh/100km - vzdialenosť 150km, nie 100km)
  - Oprava PHEV null asercií (`toBeNull` namiesto `toBeUndefined` - Rust Option::None)
  - Oprava PHEV margin testu (10L paliva pre dosiahnutie spotreby >1.92 l/100km)

## [0.14.0] - 2026-01-13

### Pridané
- **Podpora EV v exporte** - HTML export podporuje všetky typy vozidiel
  - ICE: palivo (litre, cena, zostatok, spotreba l/100km)
  - BEV: energia (kWh, cena, zostatok batérie, spotreba kWh/100km)
  - PHEV: kombinované stĺpce pre palivo aj energiu
  - Hlavička exportu zobrazuje správne parametre vozidla podľa typu
- **Prechod batérie medzi rokmi (BEV/PHEV)** - stav batérie sa prenáša medzi rokmi
  - Nová funkcia `get_year_start_battery_remaining()` analogická k `get_year_start_fuel_remaining()`
  - Rekurzívny výpočet stavu batérie z predchádzajúceho roka
  - Ak neexistujú dáta z minulého roka, použije sa `initial_battery_percent × capacity`

### Opravené
- **Varovania kompilátora EV kódu** - zníženie z 8 na 1 varovanie
  - Pridané `#[allow(dead_code)]` pre pomocné funkcie určené na budúce použitie
  - Odstránené varovania pre `uses_fuel()` a `uses_electricity()` (teraz použité v exporte)
  - Zostáva: `calculate_buffer_km` (out of scope, riešené v task 37)

### Testy
- **Aktivované BEV/PHEV integračné testy** - odstránené `.skip` z testov v `bev-trips.spec.ts` a `phev-trips.spec.ts`
  - Backend bol opravený v predchádzajúcej verzii (db.rs obsahuje energy polia)
  - Odstránené zastaralé TODO komentáre

### Odstránené
- **Čistenie mŕtveho kódu** - odstránenie nepoužívaného kódu a oprava varovaní kompilátora (17→1 varovanie)
  - Odstránený kód funkcie "auto-suggest compensation trip" (zjednodušená vo v0.12.0)
    - `CompensationSuggestion` struct, `generate_target_margin()`, `find_matching_route()`, `build_compensation_suggestion()`
    - Tauri príkaz `get_compensation_suggestion`
    - Frontend funkcia `getCompensationSuggestion()` a TypeScript typ
  - Odstránené nepoužívané Route CRUD operácie z `db.rs`
    - `create_route()`, `get_route()`, `update_route()`, `delete_route()`, `populate_routes_from_trips()`
    - Ponechané: `get_routes_for_vehicle()`, `find_or_create_route()` (aktívne používané)
  - Odstránený súbor `error.rs` (AppError enum nikdy nepoužitý)
  - Odstránená funkcia `is_dummy_trip()` z `export.rs`
  - Odstránená metóda `Receipt::is_assigned()` z `models.rs`

## [0.13.1] - 2026-01-13

### Opravené
- **Tmavý režim - kompletné tlmené štýlovanie** - oprava všetkých svetlých prvkov v tmavom režime
  - Odznaky typu vozidla (ICE/BEV/PHEV) - tlmené pozadia namiesto svetlých
  - Všetky tlačidlá (Skenovať, Rozpoznať, Export, Uložiť, Odstrániť, Pridať vozidlo)
  - Aktívne stavy filtrov a prepínačov
  - Pravidlo: tmavé tlmené pozadie + jasný farebný text (nie biely text na jasnom pozadí)
- **Syntax a štýl** - opravy varovaní kompilátora
  - Explicitná životnosť v `db.rs` (`MutexGuard<'_, SqliteConnection>`)
  - Klávesová navigácia pre modálne okno vozidla (Escape na zatvorenie)
  - Odstránený prázdny CSS `.trip-section {}`
  - Prístupnosť prepínača témy - použitý `<fieldset>` + `<legend>`

### Dokumentácia
- **Analýza mŕtveho kódu** - zdokumentované 17 varovaní kompilátora v `_tasks/_TECH_DEBT/03-dead-code-and-warnings.md`
  - EV scaffolding (ponechať pre task 19)
  - Route CRUD pre plánovanú funkciu BIZ-005
  - Skutočne mŕtvy kód na odstránenie (AppError, buffer_km, atď.)

## [0.13.0] - 2026-01-12

### Pridané
- **Tmavý režim (Dark Theme)** - podpora svetlej a tmavej témy s automatickou detekciou systémových preferencií
  - Prepínač v Nastavenia → Vzhľad (Podľa systému / Svetlá / Tmavá)
  - Automatické prepínanie pri zmene systémových preferencií
  - Trvalé uloženie preferencie v `local.settings.json`
  - CSS premenné pre konzistentné farby vo všetkých komponentoch
  - Kompletná migrácia všetkých stránok a komponentov na CSS premenné
- **Rozpoznávanie iných nákladov** - skenovanie a priradenie dokladov za umytie auta, parkovanie, diaľničné poplatky, servis a pod.
  - AI automaticky rozpozná či ide o tankovanie (má litre) alebo iný náklad
  - Multi-stage matching: doklad s litrami ktorý nezodpovedá tankovaniu (napr. ostrekovač 2L/5€) sa klasifikuje ako iný náklad
  - Pri priradení k jazde sa automaticky vyplní pole "Iné náklady" s názvom predajcu a popisom
  - Filter dokladov podľa typu (⛽ Tankovanie / 📄 Iné náklady)
  - Vizuálne rozlíšenie dokladov ikonami
  - Ochrana proti kolízii - jazda môže mať len jeden doklad iných nákladov

### Opravené
- **Tmavý režim - čierny text** - oprava čierneho textu v tmavom režime pre tabuľky, formulárové prvky a tlačidlá filtrov
- **Triedenie v stĺpci Akcie** - odstránené nechcené triedenie pri kliknutí na hlavičku stĺpca Akcie
- **Overovanie dokladov iných nákladov** - doklady bez litrov sa teraz správne párujú s jazdami podľa ceny (`other_costs_eur`)
  - Indikátor v navigácii zobrazuje len nepárované doklady (ADR-008: výpočet v backende)
- **Float→Double typ v Diesel schéme** - oprava chyby kompilácie kde `f64` vyžaduje `Double`, nie `Float`
- **Nekonečná rekurzia v year_start_odometer** - prepísané na iteratívny prístup
- **Chybný počiatočný stav ODO pri prechode na nový rok** - pri zobrazení roku 2026 sa používal statický `initialOdometer` vozidla namiesto posledného ODO z predchádzajúceho roku
  - Príčina: Frontend používal `vehicle.initialOdometer` (hodnota z vytvorenia vozidla) pre všetky roky
  - Oprava: Backend teraz vracia `yearStartOdometer` - posledný ODO z predchádzajúceho roku
  - Pridaná funkcia `get_year_start_odometer()` s rekurzívnym vyhľadávaním v predchádzajúcich rokoch
  - Pridané 3 testy pre prechod ODO medzi rokmi

## [0.12.0] - 2026-01-10

### Opravené
- **Výpočet priemernej spotreby v štatistikách** - priemerná spotreba sa počíta len z uzavretých období plných tankov
  - Predtým: zahŕňala aj jazdy po poslednom tankovaní (skreslený priemer)
  - Teraz: zobrazuje presný priemer zodpovedajúci hodnotám v tabuľke
  - Odchýlka sa zobrazí len ak existujú uzavreté obdobia

### Zmenené
- **Zjednodušený banner prekročenia spotreby** - odstránená funkcionalita pridania kompenzačnej jazdy
  - Zobrazuje len upozornenie a potrebné km na kompenzáciu
  - Používateľ si jazdu pridá manuálne podľa vlastného uváženia
- **Štandardizácia názvov vlastností (snake_case → camelCase)** - zjednotenie pomenovaní na Rust-TypeScript hranici
  - Rust štruktúry používajú `#[serde(rename_all = "camelCase")]` pre JSON serializáciu
  - TypeScript typy a Svelte komponenty používajú camelCase (napr. `licensePlate`, `distanceKm`)
  - Konzistentné s JavaScript/TypeScript konvenciami a existujúcim PreviewResult

## [0.11.0] - 2026-01-09

### Pridané
- **VIN a meno vodiča** - nové voliteľné polia pre vozidlá (PR #2 od @marekadvocate)
  - VIN (Vehicle Identification Number) pre jednoznačnú identifikáciu vozidla
  - Meno vodiča pre dokumentáciu
  - Zobrazenie v hlavičke exportu (HTML/PDF)
  - Inkrementálna migrácia pre existujúce databázy

### Zmenené
- **CI: Paralelné spúšťanie testov** - backend testy a integračné testy bežia súčasne
  - Odstránená závislosť `needs: backend-tests` z integration-tests jobu
  - Úspora ~3 minúty na každom CI behu (build Tauri app začína ihneď)
- **Migrácia na Diesel ORM** - kompletná výmena rusqlite za Diesel pre typovo bezpečné databázové operácie
  - Compile-time kontrola INSERT/UPDATE operácií (zachytí chýbajúce stĺpce pri kompilácii)
  - Row structs pattern pre čistý mapping medzi DB a doménovými modelmi
  - Embedded migrations pre automatickú inicializáciu DB
  - Rozdelenie db.rs a db_tests.rs podľa projektu (pattern ako calculations)
  - Všetkých 132 testov prechádza, existujúce DB súbory zostávajú kompatibilné

### Opravené
- **Strata presnosti desatinných čísel** - oprava chyby kde sa 5.1 zobrazovalo ako 5.099999904632568
  - Príčina: Diesel CLI generoval Float (32-bit) namiesto Double (64-bit) pre SQLite REAL stĺpce
  - Oprava: Zmena Float → Double v schema.rs a f32 → f64 v Row structs

## [0.10.0] - 2026-01-07

### Pridané
- **Komplexná sada integračných testov** (61 testov) - pokrýva kritické používateľské scenáre
  - Tier 1 (39 testov): Jazdy, spotreba, export, BEV/PHEV, prechod medzi rokmi
  - Tier 2 (13 testov): Zálohovanie, doklady, nastavenia, správa vozidiel
  - Tier 3 (9 testov): Kompenzačné jazdy, validácia, viac vozidiel, prázdne stavy
- **Stupňované spúšťanie testov** - Tier 1 pre PR (rýchla spätná väzba), všetky pre main
- **Seedovanie DB cez Tauri IPC** - testy seedujú dáta priamo cez invoke() bez priameho prístupu k DB
- **Filtrovanie dokladov podľa vozidla** - na stránke Doklady sa zobrazujú len nepriradené bločky + bločky aktuálneho vozidla
- Automatický výber vozidla pri štarte aplikácie (ak nie je nastavené, vyberie sa prvé)
- Databázový index na `vehicle_id` pre rýchlejšie vyhľadávanie dokladov

### Opravené
- Automatický výpočet spotreby a zostatku paliva pri použití autocomplete pre trasu (predtým sa prepočítalo len pri manuálnej zmene km)
- Vymazanie vozidla najprv odpojí všetky priradené bločky (predtým zlyhalo kvôli FK constraint)
- Indikátor bločkov v navigácii teraz počíta len bločky pre aktívne vozidlo (predtým počítal všetky)
- Výber vozidla už nezobrazuje prázdnu možnosť (ak existujú vozidlá)
- Overovanie bločkov (`verifyReceipts`) teraz počíta len bločky pre aktívne vozidlo (predtým počítalo všetky)
- Zmena typu vozidla (ICE → BEV/PHEV) teraz funguje správne ak vozidlo nemá žiadne jazdy

## [0.9.0] - 2026-01-07

### Pridané
- **Podpora elektrických vozidiel (BEV) a plug-in hybridov (PHEV)**
  - Nový typ vozidla s výberom: ICE (spaľovacie), BEV (elektrické), PHEV (hybridné)
  - Kapacita batérie, základná spotreba (kWh/100km), počiatočný stav batérie (%)
  - Výpočty energie: spotreba kWh, zostatok batérie v kWh aj percentách
  - Podpora pre nabíjanie: čiastočné/plné nabitie, manuálna korekcia stavu batérie (SoC override)
  - Podmienené stĺpce v tabuľke jázd: palivo pre ICE/PHEV, energia pre BEV/PHEV
  - Export podporuje BEV vozidlá s energetickými štítkami a súhrnmi
  - 26 nových unit testov pre výpočty energie a PHEV (vrátane calculate_energy_grid_data)
  - Integračné testy pre vytváranie BEV vozidiel cez UI
  - **PHEV integrácia výpočtov** - elektrina sa spotrebúva najprv, potom palivo; marža sa počíta len z km na palivo
  - **UI pre SoC override** - rozbaľovací vstup (⚡) v bunke batérie pri úprave existujúcej jazdy
- Testy pre biznis logiku: čiastočné tankovanie, varovania o dátume/spotrebe, zostatok paliva, prenos paliva medzi rokmi (15 nových testov)
- Claude Code hooks: automatické spustenie testov pred commitom, pripomienka na changelog
- Nový skill `/verify` pre kontrolu pred dokončením úlohy
- Nové review skills pre iteratívnu kontrolu kvality:
  - `/plan-review` - kontrola plánov pred implementáciou (úplnosť, realizovateľnosť)
  - `/code-review` - kontrola kódu s automatickým spustením testov
  - `/test-review` - kontrola pokrytia testami s konvergenciou
- Analýza best practices pre iteratívne review workflow (`_tasks/23-iterative-review-analysis/`)

### Zmenené
- Review skills prepracované na dvojfázový workflow: najprv analýza a dokumentácia zistení, potom aplikácia schválených zmien po manuálnom review používateľom

### Opravené
- Autocomplete účelu jazdy teraz funguje naprieč všetkými rokmi (predtým len v aktuálnom roku)
- Priradenie dokladu k jazde používa správne poradie parametrov (oprava chyby energyKwh)
- Priradenie dokladu k jazde štandardne nastaví plnú nádrž (predtým čiastočné tankovanie)
- **Vytvorenie BEV vozidla** - opravená chyba NOT NULL constraint na tank_size_liters (migrácia 006)
- **Predvolená hodnota plnej nádrže** - opravená regresia z false na true pri vytváraní nových jázd

## [0.8.0] - 2026-01-05

### Pridané
- E2E integračné testy pomocou tauri-driver + WebdriverIO
- Automatická CI pipeline pre testovanie (GitHub Actions)
- Podpora pre izolovanú testovaciu databázu cez premennú prostredia `KNIHA_JAZD_DATA_DIR`

### Opravené
- Zostatok paliva sa správne prenáša medzi rokmi (predtým sa každý rok začínal s plnou nádržou)

## [0.7.0] - 2026-01-01

### Pridané
- Tlačidlo na obnovenie optimálnej veľkosti okna (zobrazí sa len ak okno nemá predvolenú veľkosť)
- Živý náhľad spotreby pri úprave jázd - zostatok paliva a spotreba sa aktualizujú pri každom stlačení klávesy

### Zmenené
- Živý náhľad spotreby: percento marže sa zobrazuje vždy - zelená farba pri dodržaní limitu, červená pri prekročení 20%

### Opravené
- Živý náhľad spotreby: náhľad sa zobrazí hneď pri začatí úpravy riadku (nie len po zmene hodnoty)
- Živý náhľad spotreby: správne umiestnenie náhľadovej jazdy v chronologickom poradí pre výpočet spotreby
- Zjednotená výška vstupných polí v riadku úprav (tabuľka jázd)
- Pridané medzery medzi vstupnými poľami v riadku úprav
- Km a ODO zobrazené ako celé čísla (bez desatinných miest)

## [0.6.0] - 2025-12-30

### Pridané
- Filtrovanie dokladov podľa roku - podpora pre ročnú štruktúru priečinkov (2024/, 2025/)
- Automatická detekcia štruktúry priečinka s bločkami (plochá vs. ročná)
- Upozornenie pri neplatnej štruktúre priečinka (mix súborov a priečinkov)
- Indikátor nezhody dátumu - keď dátum z OCR nezodpovedá priečinku
- Rozdelenie synchronizácie dokladov na dve tlačidlá: "Skenovať priečinok" a "Rozpoznať dáta"
- Zobrazenie počtu čakajúcich dokladov na tlačidle OCR
- Priebežný ukazovateľ spracovania OCR (X/Y)

### Zmenené
- Zjednodušenie príkazov (commands) - príkazy teraz len odkazujú na skills

### Opravené
- Preklad tlačidla "Sync" na "Načítať" na stránke Doklady
- Aktualizácia počtu dokladov v navigácii pri zmene dát (skenovanie, OCR, úprava jázd)
- Prepínanie roku a filtrov na stránke Doklady

## [0.5.0] - 2025-12-30

### Pridané
- Dokumentácia nastavenia Doklady (AI OCR) v README - konfigurácia Gemini API kľúča a priečinka s účtenkami
- Zobrazenie cesty ku konfiguračnému priečinku v upozornení na stránke Doklady s tlačidlom na otvorenie priečinka
- Vzorový konfiguračný súbor `local.settings.json.sample` s príkladom Windows cesty (pozor na dvojité spätné lomky)
- Zobrazenie vzorového obsahu konfiguračného súboru priamo v upozornení na stránke Doklady

## [0.4.0] - 2025-12-30

### Pridané
- Modul Doklady - skenovanie účteniek z priečinka a automatická extrakcia údajov pomocou AI (Gemini)
- Automatické overovanie dokladov - párovanie účteniek s jazdami podľa dátumu, litrov a ceny
- Súhrnný panel overenia na stránke Doklady ("X/Y overených, Z neoverených")
- Indikátor chýbajúceho dokladu (⚠) pri jazdách s tankovaním bez spárovanej účtenky
- Legenda nad tabuľkou jázd s počtom pre každý typ indikátora (čiastočné tankovanie, bez dokladu, vysoká spotreba)
- Počet dokladov vyžadujúcich pozornosť vedľa odkazu "Doklady" v navigácii
- Manuálne pridelenie dokladov - modálne okno výberu jazdy pre neoverené doklady
- Hromadné spracovanie čakajúcich dokladov - tlačidlo "Spracovať čakajúce" na stránke Doklady
- E2E testovanie s Playwright
- Podpora lokálneho súboru nastavení (prepísanie predvolených hodnôt)
- Internacionalizácia (i18n) - podpora slovenčiny a angličtiny v celej aplikácii vrátane PDF exportu

### Opravené
- Poradie krokov v release workflow (build až po push)

## [0.3.0] - 2025-12-29

### Zmenené
- Predvolené radenie: najnovšie záznamy hore
- "Prvý záznam" sa radí spolu s ostatnými jazdami pri zoradení podľa dátumu
- Export používa aktuálne nastavenie radenia a obsahuje "Prvý záznam"

## [0.2.0] - 2025-12-29

### Pridané
- Možnosť vymazať zálohy
- Výber roku v hlavičke aplikácie

### Opravené
- Oprava reaktivity dropdown-u pre výber roku
- Export: dummy riadky (0 km) sa nezapočítavajú do súčtov
- Autocomplete pre odkiaľ/kam: oprava generovania trás pri úprave jázd

## [0.1.0] - 2024-12-28

### Pridané
- Evidencia jázd s automatickým výpočtom spotreby
- Sledovanie tankovania a zostatku paliva (zostatok)
- Upozornenie pri prekročení 20% limitu nadpotreby
- Návrhy kompenzačných jázd pre dodržanie limitu
- Automatický výpočet ODO z predchádzajúcej jazdy
- Pamätanie trás s automatickým dopĺňaním vzdialenosti
- Zálohovanie a obnova databázy
- Export (HTML náhľad s tlačou do PDF)
- Podpora pre čiastočné tankovanie
- Ročné prehľady (každý rok = samostatná kniha jázd)
