# Récupère les images de Capri, chacune depuis son dépôt d'origine, à une révision figée, et
# vérifie l'empreinte SHA-256 de chaque fichier. Voir CREDITS.md pour leur provenance.
#
# - mochiiwuff/capri-desktop : le dessin debout, les visages, l'introduction (assets\capri\) ;
# - lachydotmcg/capri-desktop : sa pose assise, sa pose debout et sa pose allongée, dessinées par
#   l'artiste de ce projet (assets\capri\perch\, assets\capri\stand\, assets\capri\laydown\), les
#   planches de sa vie (elle apparaît, elle s'efface, elle marche, elle pend, elle se relève, elle
#   sourit, elle dort debout, elle se réveille : assets\capri\life\) et
#   l'intro « Up close » du lancement
#   (assets\capri\intro\), dont ce dépôt ne nomme pas l'auteur. PolyForm Noncommercial 1.0.0 :
#   usage non commercial seulement. Jamais les planches ni l'intro que ce dépôt crédite à
#   quelqu'un d'autre.
$ErrorActionPreference = 'Stop'
$Dest = Join-Path (Split-Path -Parent $PSScriptRoot) 'assets\capri'

function Fetch($Repo, $Commit, $From, $To, $Files) {
    New-Item -ItemType Directory -Force -Path $To | Out-Null
    foreach ($name in $Files.Keys) {
        $out = Join-Path $To $name
        $hash = $Files[$name]
        if ((Test-Path $out) -and ((Get-FileHash $out -Algorithm SHA256).Hash.ToLower() -eq $hash)) { continue }
        $part = "$out.part"
        Invoke-WebRequest -UseBasicParsing -Uri "https://raw.githubusercontent.com/$Repo/$Commit/$From/$name" -OutFile $part
        $got = (Get-FileHash $part -Algorithm SHA256).Hash.ToLower()
        if ($got -ne $hash) {
            Remove-Item $part
            throw "Empreinte inattendue pour $name ($got) : fichier refusé."
        }
        Move-Item -Force $part $out
        Write-Host "ok  $name"
    }
}

# 2026-11-09
Fetch 'mochiiwuff/capri-desktop' 'c011764ca1fdbd191925321e3aaa8af5b84babe8' 'assets/capri' $Dest ([ordered]@{
    'capri-cutout.png' = 'd2b505f3a649f7ded725835d7f33dc5402d4f3c3f867f313310e394ebec9b45d'
    'capri-face.png' = '56d2546d06ec389f46ab3bce265524e8f3fd46ea7b8a666b4886984e83a0bba0'
    'capri-full.png' = '7df28bdd6a264307d3a25bafaf12c2bba308d5aecd2dc03dcc9b176109f21aeb'
    'cutin-eyes.png' = 'a0d6fb18b7a384f866d9151c859c0e8762328c933af785fb128c524e3ae36852'
    'cutin-grin.png' = '24b98c9f7e717aefb7855cd7b9532fec0bd24e29a1d15713408332d8ecdb3d65'
    'cutin-laugh.png' = 'e856783445e411536e4d34a7622a83405f8b3d2da2786883a2146105a8f16496'
    'cutin-look.png' = 'ec693184070926921e0f7b3b5d325a2acf4405bb05540ccc09ba97e297192f4e'
    'cutin-many.png' = '3e374eca7ab4d1d3401c3d5bc82499e20edd4ceb5029e868d4f55353d9f2e5a4'
    'face-aside.png' = 'b559b2678ec42439fb2b2801dcffcc47c33bb6c48f33f97f31985609d51ba4d6'
    'face-calm.png' = 'befe8f647c6d12058b3c710519ea49b5750502732d6e10c80a04b4d9f754c6b8'
    'face-laugh.png' = '89cbf307dee4421532fe02959a75fdce6322ad2dd1063b1cd5b4b5a22e32594f'
    'face-look.png' = 'fe589f8a1ad8f8e5bdd3dd9bb9304a6da723e7678ca9cfc8d72eb4301ccbc9e5'
    'face-many.png' = '9263f26c5ffb45a7981b2c11bb348be6f4ca3bfbba787517da1f77d421145e09'
    'face-smug.png' = '37dec337c2825a63cf4697de04c57192a4f650d92697de2108c6928e74bf2299'
    'face-wide.png' = '56bd354b6df06202453b189c72c4f1cccd69b9dfb74628c014bd73a41c92371e'
    'intro-grab.webp' = 'def390fa517e44376cce6f4ff86ebebd74e67d71290ccc8406dbe8da1867bb84'
    'intro-happy.webp' = '59b6f223e88a623da0a9d58251275f974662504cc62238e264273920108267ee'
    'intro-mouth1.webp' = 'f2e9ed502e55f097e86dc278ad424374b98bada206385d2b220e1e2acbbe7076'
    'intro-mouth2.webp' = '0458d7be033bf8507fa9fc040657cf6d07ffc7c25b4a802fb04ec9b00c0da07b'
    'intro-mouth3.webp' = 'c1acf8ba1312c5194fefa666ccb3fe960c9177b1f8b86d7e1e2bc6c692409c26'
    'intro-smear.webp' = '3b883513eb88179bb03ad94b17c1a777a9b1ea307be72802d82fefd1eaa0f1d1'
    'intro-wave1.webp' = '76f6f2fa0aa71fd761f72bbdf51d1be8babcfe5d0f7b0cf796659bd500f50b73'
    'intro-wave2.webp' = 'c14cbd4a64ca2bb48c30f9a51f5bda2f7d93de2a54e65cd955c58a89652b9b1b'
    'intro-wave3.webp' = '66134c6cdd5b502ad0b52fb0f5db33901164f098b33384f222dfe4df54583ed8'
})

# 2026-11-23 (une seule révision pour ce dépôt ; les images de la pose assise et de la pose debout
# n'ont pas changé depuis celle du 2026-11-11) ; seulement la pose assise, de l'artiste du projet,
# et son côté gauche, dessiné à part par l'artiste (`_flipped`, ajoutées le 2026-12-02 : rangées
# retournées, pour être affichées en miroir)
Fetch 'lachydotmcg/capri-desktop' 'b40fc2ed271976545c7a06ef78038a07a38f1dd5' 'assets/sprites' (Join-Path $Dest 'perch') ([ordered]@{
    'perch.png' = '431e418dcb419d92a2893ec026493ce9fd8b6e5942b76c734e53c459ff9df66b'
    'perch_arrive.png' = 'b9091804740d6e71a16292ecd296748e3ef5ba668f30f62c96d5f7613621abd7'
    'perch_blink.png' = 'bb67abb8470fb0e006daba804d120d846805da55431691d05fbb95cd99800233'
    'perch_leave.png' = '61027b971f66b966e99247283636a8545070ad7d33fa5d7cf797536d1386ab78'
    'perch_music.png' = '358a49b783ada47453f3a64113310121a2e6379749492109f31a5c943fe0cf15'
    'perch_talk.png' = '0f2cdeb193b805dd379d05cb8fc6a8ea1dcba1b197ad3c0731204d91862069d7'
    'perch_glitch.png' = '195c2e1b0c87a8ac0f37438f899e8fee9248fa488f3437f7e001b1a88e2ccb1f'
    'perch_blink_glitch.png' = '57d521c58fd3e6fe55e44d602a3cb34479d23fc39435093fe8193a1cb7ae8348'
    'perch_flipped.png' = '3dc01ef943d5a3a3fab4e88d6c937f7609f88d37c42cd2fcf5ef1aec82f4d845'
    'perch_blink_flipped.png' = '14d30bd95e8697032e8636086323ed2f6ba526267c7c9f4fc4d564f0d97e6a94'
    'perch_talk_flipped.png' = '49ff4a2cedd2e8616124cba32c6c48246282b1f8452ffb13876c2d57cd0155d4'
    'perch_music_flipped.png' = '89735935b55e2a8e37803447ed1bd77c047913f6309aa99e059027bc016969b0'
    'perch_arrive_flipped.png' = 'd416fadf1d6902815a682aa342c57a49c5c6fe06082616c18ab55982c1121546'
    'perch_leave_flipped.png' = '826fd106fdf1d0234aafa5f284baa614ac8cf0ae868e1806d3ca2093c2908eed'
    'perch_glitch_flipped.png' = '3f69ced1e3da97d87caa60e5d436897285094b2d914c07cd59a5d324905ea8a5'
    'perch_blink_glitch_flipped.png' = '0a0eae658da5b968b1996cd735ea30c026e83d83488a77c21d78c60948d5469c'
})

# même dépôt, même révision ; seulement sa pose debout, la boucle que le dépôt attribue à l'artiste,
# et son côté gauche, dessiné à part par l'artiste (`_flipped` : rangées retournées, pour être
# affichées en miroir ; pas de bouche retournée)
Fetch 'lachydotmcg/capri-desktop' 'b40fc2ed271976545c7a06ef78038a07a38f1dd5' 'assets/sprites' (Join-Path $Dest 'stand') ([ordered]@{
    'idle.png' = 'a3657cdd00c8b730b215510a8ed3599b6c646a4b2e953d68399ac8afaf9cd0a1'
    'idle_blink.png' = '16dddd29ff55790654f974298845f43f28d978ea18c21a28727fafb531a9a178'
    'idle_mouth.png' = 'e8c3e5fbdeb1647406da3149e4f24ff129d723e905d4b42585fca89efdcba75f'
    'idle_blink_glitch.png' = '34b25c40e7d1d39b8bc236855221f7f46ef49f9cccbf14eba5d27db7088cd4b6'
    'idle_flipped.png' = 'd42b71da6cf74dbca88733e7d12cf1a5d9da432dfd0c59071aa5ca42c15af86c'
    'idle_blink_flipped.png' = '79894cbde8e4e8bc15412124ec7bdbced547cee1ea664d5149cb321b00f2b56e'
    'idle_blink_glitch_flipped.png' = 'e0994e2aab07dfca6c2899cae715cfb74469c21853598ed39289274e8acf8852'
})

# même dépôt, même révision ; les planches de sa vie : elle apparaît, elle s'efface, elle marche,
# elle pend (tenue), elle se relève, elle sourit. Le dépôt ne nomme pas leur auteur ; sa licence
# dit que tout son dessin est de son artiste, et son README ne les range pas parmi les parties
# faites par d'autres (voir CREDITS.md)
Fetch 'lachydotmcg/capri-desktop' 'b40fc2ed271976545c7a06ef78038a07a38f1dd5' 'assets/sprites' (Join-Path $Dest 'life') ([ordered]@{
    'arrive.png' = 'be03a983e65d2de7fc9ef3f992759610431ee5f4a750af580d36dfe607ca51c7'
    'leave.png' = '40b52533b57ab33c896a050f9968f639dcea8203d61ab717e1e0140d59b18d58'
    'walk.png' = '68d8cc71cde4a240447f190136a075e10ef6f71520015cdee8ceefc202b2aebd'
    'dangle.png' = '0d92f9ece48e0c0ccc728cb49322227c73f34458b14eb32606020bf3c5c98b5f'
    'glitch.png' = 'f108f696a36db25de2162b128982ef30ae1c066b6594885b284bab8b22d80252'
    'grin.png' = '760e8f9378389d6776f9e2477ffcb9e2c62a0a56bffce328c5d8c6710b21dbd4'
    'sleep.png' = 'f6dd6452ec73eebf1a04e4720771e1cd6f18c383aff3b1590478d12324f971a5'
    'wake.png' = '89a0ba1f5f000a310224ea074ff27c51da864301071a083c157f2213116555ba'
})

# même dépôt, même révision ; sa pose allongée, du nouveau jeu de son artiste (le commit
# ff478644 du dépôt : « …in her artist's new lay-down frames… ») : elle s'allonge sur son bord,
# cligne, parle, dort, et s'en efface ; et son côté gauche, dessiné à part par l'artiste
# (`_flipped`, ajoutées le 2026-12-02 : rangées retournées, pour être affichées en miroir). Pas
# son clignement glitché, ni sa variante retournée
Fetch 'lachydotmcg/capri-desktop' 'b40fc2ed271976545c7a06ef78038a07a38f1dd5' 'assets/sprites' (Join-Path $Dest 'laydown') ([ordered]@{
    'laydown.png' = 'c13153f60c3543efaea6006bfa64221a5923651bae382aa302d6801ac7704cbf'
    'laydown_blink.png' = '4cf6bc933bd3384610e6a1c6f0e287e23a1feb5ef0863204f8adbd47fbe4f32c'
    'laydown_talk.png' = 'f0c36e913cea82b0595383befdf3e0f7a583c405d587091d8822bfa5b0886634'
    'laydown_sleep.png' = '5a747bbe66379e4f65f3f398a97198d8182eac5cd52c40aa4bf4ba8f3905dc49'
    'laydown_glitch.png' = '6f8b2461d3560d23b2516de41affb96e4368d7d34b807a5655d46ea8a7dc417a'
    'laydown_leave.png' = '59bbad7255ac06957cdd8ddead9fd1393e5a0e4719c42c74c41a0c4be017cfcb'
    'laydown_flipped.png' = '42346f75a80dd0753ce2ffab34719c6af5f019afa5098541ef57d3a3755c9fbb'
    'laydown_blink_flipped.png' = 'fd3dc72c5b560bea8e6036a3d6fb7f79dc4007d4b77b8430dd69b1a1f2a2d5bf'
    'laydown_talk_flipped.png' = '6d246172d6d23b8ea297656ad837b6e88cc5c79a58032b57097f48a77f580ee5'
    'laydown_sleep_flipped.png' = '2926fb9127e9df6e723a640d8f02b95e323e4022cd1d6b38429e2bcfc7e2cf7a'
    'laydown_glitch_flipped.png' = '1466e59b5dfe55b7f41437df6dfb058fe958628a99927eb73c8d02c1088e7eef'
    'laydown_leave_flipped.png' = 'ee5dcfd21b852c4587206b5957abd0a3993fcd1f69aac3fffcc70f2864edc83e'
})

# même dépôt, même révision ; l'intro « Up close » du lancement (22 images de 1920 × 1080 : elle
# surgit dans l'écran, regarde autour d'elle, colle son visage à la vitre, puis repart). Le dépôt
# ne nomme pas son auteur (comme pour les planches de sa vie) ; jamais l'autre intro, « Peek »,
# qu'il crédite à quelqu'un d'autre
Fetch 'lachydotmcg/capri-desktop' 'b40fc2ed271976545c7a06ef78038a07a38f1dd5' 'assets/intros/up-close' (Join-Path $Dest 'intro') ([ordered]@{
    '01.png' = 'f39b7742e73791c45c7bcbe52fea6b6b297a8990b317683b9062db5193c15331'
    '02.png' = '5c32119cf1f6dda6e2988273a1735f87dff2380927ed5bea2b08454ed482fc51'
    '03.png' = '0d63bcf0b57fe40dac16b93792ee7324e91792c1dbaf9f09dfc16b9cd0207791'
    '04.png' = 'fd563c1b24575cda44de84a1877e37297c26f97c9dab86fed6dde8e5de64291e'
    '05.png' = 'df010a8f98676800711e890790236edec13adae1db619bb1bf12d7fcc0019203'
    '06.png' = 'b09ca7efaf8e27c4082b0a7bae10c7bd2fffde78680bedcada2579119cda3381'
    '07.png' = 'be9b9de1f7bc974f18118227dd0daa9c3eaeb20353c34377fac3e52906755366'
    '08.png' = '896f20f3c040a6bf79feeaa460641c27c682711620aaf61f6063374604dc4203'
    '09.png' = '34a5f7935687dfdc6129b778847ff28a2ed58cbab25bf5df25f3ea854a9d2110'
    '10.png' = '83fb13c3c0d46ad4cc9877c20a8e01dbf0c7ef33b7e38df244e1a5ce06b85259'
    '11.png' = '60e596279892b02e9e8699393eecdd8fbf14084adbd64b7e9a891d0c6f624ebb'
    '12.png' = 'd199999dc8439174d8cbf2474c46abd40c50de36b8522d23c1560ea1368517f7'
    '13.png' = 'a71765bbce2afa4f4d430d39db89f6bd0225e82c2b09a62c07da32d550b0b6f2'
    '14.png' = 'abf3dc152b2da85283cfdde3aaf1c998a55dbc9d71afb9976e829e7e8cc46c72'
    '15.png' = '9da9530426eb911a3b1cdeff7a157a8e4763b4eada1f531eda9f8a5031c02e54'
    '16.png' = '84940d8e4e69dcd3d606089fc5aac8ff34ae8966fd0eb229964ea4d7a40ed269'
    '17.png' = 'e426ba8e4499679091eac41fee26c59cc04588201c0eb6e090dfc38e823bcc3e'
    '18.png' = '58b67ed10911aa23068c772f5f23e235cf96630808831f69d0b19a164349b8ac'
    '19.png' = 'f3fcfc98c6584037aa0b7468bdb8deaa130bffaaaac57910960ee1ca61fafa03'
    '20.png' = '6288d487e8d2c031a8ec5d369eef1f9bdf9ac6aae3e2c8ca9c50ed5e7d0afe07'
    '21.png' = '6eddfbc77ef8b5fe92c25ebf5fa7fb61b030cc8eb3c98297e92c80138f18ca2e'
    '22.png' = '6eddfbc77ef8b5fe92c25ebf5fa7fb61b030cc8eb3c98297e92c80138f18ca2e'
})

Write-Host "Images prêtes dans $Dest"
