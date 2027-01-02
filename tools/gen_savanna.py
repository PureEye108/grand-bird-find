"""Adds the animals of the Serengeti and three more birds of Hoi An to src/data.rs and src/hab.rs (run once), and makes their photos and calls.
Data: GBIF counts, iNaturalist photos and calls (free licences), texts: see CREDITS.txt."""
import json, re, subprocess, sys
from pathlib import Path
U = Path(sys.argv[1]); R = Path(__file__).parent.parent
g = json.load(open(U/'saf/gbif.json')); g2 = json.load(open(U/'saf/gbif2.json')); h = json.load(open(R/'tools/hoian_more.json'))
M = json.load(open(U/'saf/meta.json')); M2 = json.load(open(U/'saf/meta2.json')); MH = json.load(open(U/'ha/meta.json'))
N = ['Jan','Feb','Mar','Apr','May','Jun','Jul','Aug','Sep','Oct','Nov','Dec']
def month(n, all_, lo=.45):
    r = [a/max(b,1) for a, b in zip(n, all_)]; t = max(r)
    return [0.0 if a == 0 and sum(n) < 200 else round(max(lo, .3+.7*x/t), 2) for a, x in zip(n, r)]
def when(m):
    k = [i for i in range(12) if m[i] > 0]
    if len(k) == 12: return ['All year', 'Quanh năm']
    return ['Noted in ' + ', '.join(N[i] for i in k), 'Có ghi nhận: tháng ' + ', '.join(str(i+1) for i in k)]
# id, animal, sci, en, vi, cm, size, coin, away, perches, hours, hour text, look, find, iucn, alt, home, eats, know, photo, call
D = [
('cegret',0,'Ardea coromanda','Eastern Cattle Egret','Cò ruồi',50,['46 to 56 cm','46 đến 56 cm'],15,11,['ground','wade'],[[5.5,18.0]],['all day','cả ngày'],
 ['White, with a short yellow bill and a short neck. In the nesting season the head, neck and back turn orange.','Màu trắng, mỏ vàng ngắn, cổ ngắn. Vào mùa làm tổ, đầu, cổ và lưng chuyển màu cam.'],
 ['In fields beside buffaloes and cows, also on their backs. It likes dry grass more than other egrets do.','Ngoài ruộng bên cạnh trâu bò, có khi đứng trên lưng chúng. Nó thích cỏ khô hơn các loài cò khác.'],
 ['Least Concern','Ít lo ngại'],[['Little Egret','Cò trắng','Its bill is long and black.','Mỏ dài và đen.'],['Chinese Pond Heron','Cò bợ','It is brown when it stands, only the wings are white.','Khi đứng có màu nâu, chỉ cánh màu trắng.'],['Great Egret','Cò ngàng lớn','It is much larger, with a very long neck.','Lớn hơn nhiều, cổ rất dài.']],
 'Wet, Edge',['Insects that big animals wake up in the grass, also frogs','Côn trùng bị thú lớn làm bay lên khỏi cỏ, có cả ếch'],['Beside a buffalo it finds food with fewer steps than alone.','Đi cạnh con trâu, nó tìm được mồi với ít bước chân hơn so với đi một mình.'],('ha','cegret',1),None),
('sdove',0,'Spilopelia chinensis','Spotted Dove','Cu gáy',30,['28 to 32 cm','28 đến 32 cm'],10,9,['ground','road','wire','snag'],[[5.4,18.0]],['all day','cả ngày'],
 ['Pink-brown, with a black patch full of white spots on the back of the neck. Long tail.','Màu nâu hồng, sau gáy có mảng đen đầy chấm trắng. Đuôi dài.'],
 ['Gardens, field edges and quiet lanes. It walks on the ground and picks up seeds.','Vườn, bờ ruộng và ngõ vắng. Nó đi trên mặt đất và nhặt hạt.'],
 ['Least Concern','Ít lo ngại'],[['Red Turtle Dove','Cu ngói','It is smaller, with a thin black line on the neck and no spots.','Nhỏ hơn, gáy chỉ có vạch đen mảnh, không có chấm.'],['Zebra Dove','Cu vằn','It is small, with fine stripes on the breast.','Nhỏ, ngực có vằn mảnh.'],['Rock Dove','Bồ câu','It is grey and stronger, with two dark bars on the wing.','Màu xám, to khỏe hơn, cánh có hai vạch sẫm.']],
 'Park, Edge',['Seeds and grain from the ground','Hạt và ngũ cốc trên mặt đất'],['Both parents feed the young with a kind of milk from the crop.','Cả bố và mẹ nuôi con bằng một loại "sữa" tiết ra từ diều.'],('ha','bazz',4),('ha','bazz_call2.wav',2)),
('stilt',0,'Himantopus himantopus','Black-winged Stilt','Cà kheo',37,['35 to 40 cm','35 đến 40 cm'],20,15,['wade'],[[5.5,18.0]],['all day','cả ngày'],
 ['White body, black wings, thin black bill, and very long pink legs.','Thân trắng, cánh đen, mỏ đen mảnh và đôi chân hồng rất dài.'],
 ['Open shallow water, often a few together. Around Hoi An it is not often noted.','Vùng nước nông trống trải, thường có vài con cùng nhau. Quanh Hội An, loài này không hay được ghi nhận.'],
 ['Least Concern','Ít lo ngại'],[['Common Greenshank','Choắt lớn','It is grey, and its legs are green.','Màu xám, chân xanh lục.'],['Little Egret','Cò trắng','It is all white, with black legs.','Trắng toàn thân, chân đen.'],['Pied Avocet','Cà kheo mỏ cong','Its bill is curved upwards.','Mỏ cong lên trên.']],
 'Wet, River',['Water insects, small snails and crabs','Côn trùng nước, ốc nhỏ và cua nhỏ'],['For its body size it has some of the longest legs of all birds. In flight they stick out far behind the tail.','So với thân mình, nó có đôi chân thuộc loại dài nhất trong các loài chim. Khi bay, chân thò xa sau đuôi.'],('ha','hung',0),None),
('elephant',1,'Loxodonta africana','African Savanna Elephant','Voi đồng cỏ châu Phi',450,['up to 3.3 m at the shoulder','vai cao đến 3,3 m'],40,18,['herd'],[[5.5,18.4]],['all day','cả ngày'],
 ['The largest land animal. Big ears, long trunk, and both males and females have tusks.','Loài thú lớn nhất trên cạn. Tai to, vòi dài, cả con đực và con cái đều có ngà.'],
 ['In family groups near trees and water. An old female leads.','Đi thành nhóm gia đình gần cây và nước. Một con cái già dẫn đầu.'],
 ['Endangered','Nguy cấp'],[['African Forest Elephant','Voi rừng châu Phi','It is smaller, and its tusks are straight and point down.','Nhỏ hơn, ngà thẳng và hướng xuống.'],['Asian Elephant','Voi châu Á','Its ears are much smaller, and its back is round.','Tai nhỏ hơn nhiều, lưng cong tròn.'],['Hippopotamus','Hà mã','It has no trunk and stays in the water by day.','Không có vòi, ban ngày ở dưới nước.']],
 'Grass, Edge',['Grass, leaves, bark and fruit, up to about 150 kg a day','Cỏ, lá, vỏ cây và quả, đến khoảng 150 kg mỗi ngày'],['It hears deep sounds that people cannot hear, over several kilometres.','Nó nghe được những âm rất trầm mà con người không nghe thấy, từ cách xa nhiều cây số.'],('saf','elephant',0),('saf','elephant',0)),
('mgiraffe',1,'Giraffa tippelskirchi','Masai Giraffe','Hươu cao cổ Masai',470,['up to about 5.5 m tall','cao đến khoảng 5,5 m'],35,16,['herd'],[[5.5,18.4]],['all day','cả ngày'],
 ['Very long neck. Its brown patches have edges like vine leaves.','Cổ rất dài. Các mảng nâu có mép răng cưa như lá nho.'],
 ['Near acacia trees. Look for a head above the crowns.','Gần những cây keo. Hãy tìm một cái đầu nhô lên trên tán cây.'],
 ['Endangered','Nguy cấp'],[['Reticulated Giraffe','Hươu cao cổ vân lưới','Its patches are smooth, with clear white lines between them.','Các mảng nhẵn, có đường trắng rõ ở giữa.'],['Northern Giraffe','Hươu cao cổ phương bắc','Its lower legs are white, without patches.','Cẳng chân trắng, không có mảng.'],['African Savanna Elephant','Voi đồng cỏ châu Phi','It is grey and heavy, with a trunk.','Màu xám, nặng nề, có vòi.']],
 'Grass, Edge',['Leaves, most of all of acacias','Lá cây, nhiều nhất là lá keo'],['Its neck has seven bones, as many as ours. Each one is just very long.','Cổ nó có bảy đốt xương, bằng số đốt của chúng ta. Chỉ là mỗi đốt rất dài.'],('saf2','mgiraffe',1),None),
('zebra',1,'Equus quagga','Plains Zebra','Ngựa vằn đồng bằng',230,['about 1.3 m at the shoulder','vai cao khoảng 1,3 m'],20,17,['herd'],[[5.5,18.4]],['all day','cả ngày'],
 ['Black and white stripes, also on the belly. Short standing mane.','Sọc đen trắng, có cả ở bụng. Bờm ngắn dựng đứng.'],
 ['On the open plain, often together with the wildebeest.','Trên đồng bằng trống, thường đi cùng linh dương đầu bò.'],
 ['Near Threatened','Sắp bị đe dọa'],[["Grevy's Zebra",'Ngựa vằn Grevy','Its stripes are very thin, and its belly is white.','Sọc rất mảnh, bụng trắng.'],['Mountain Zebra','Ngựa vằn núi','It has a fold of skin under the throat.','Có nếp da dưới cổ họng.'],['Common Wildebeest','Linh dương đầu bò','It is grey, with horns and a beard.','Màu xám, có sừng và râu.']],
 'Grass',['Grass, also tall and hard grass','Cỏ, cả cỏ cao và cứng'],['No two zebras have the same stripes. Biting flies do not land well on stripes.','Không có hai con ngựa vằn nào có sọc giống nhau. Ruồi hút máu khó đậu lên nền sọc.'],('saf','zebra',2),('saf','zebra',0)),
('gnu',1,'Connochaetes taurinus','Common Wildebeest','Linh dương đầu bò',210,['about 1.3 m at the shoulder','vai cao khoảng 1,3 m'],20,17,['herd'],[[5.5,18.4]],['all day','cả ngày'],
 ['Grey-brown with dark stripes on the shoulder, black face, curved horns and a beard.','Xám nâu, vai có sọc sẫm, mặt đen, sừng cong và có râu.'],
 ['In herds on short grass. They follow the rain.','Đi thành đàn trên cỏ ngắn. Chúng đi theo mưa.'],
 ['Least Concern','Ít lo ngại'],[['African Buffalo','Trâu rừng châu Phi','It is black and heavy, with thick horns that meet on the forehead.','Đen và nặng, sừng dày nối liền trên trán.'],['Topi','Linh dương topi','It is shiny red-brown with dark legs.','Nâu đỏ bóng, chân sẫm màu.'],['Plains Zebra','Ngựa vằn đồng bằng','It has black and white stripes.','Có sọc đen trắng.']],
 'Grass',['Short grass','Cỏ ngắn'],['More than a million of them walk in a big circle through the Serengeti and the Mara every year.','Mỗi năm, hơn một triệu con đi thành một vòng lớn qua Serengeti và Mara.'],('saf','gnu',4),('saf','gnu',0)),
('lion',1,'Panthera leo','Lion','Sư tử',190,['about 1.1 m at the shoulder','vai cao khoảng 1,1 m'],50,14,['rest'],[[5.5,18.4]],['all day, mostly asleep','cả ngày, phần lớn là ngủ'],
 ['Sand-coloured. The male has a mane, the darker the older. Dark tuft at the end of the tail.','Màu cát. Con đực có bờm, càng già càng sẫm. Cuối đuôi có túm lông sẫm.'],
 ['In the shade or near the big rocks. It rests most of the day.','Trong bóng râm hoặc gần những tảng đá lớn. Nó nghỉ gần như cả ngày.'],
 ['Vulnerable','Sắp nguy cấp'],[['Leopard','Báo hoa mai','It has black rosettes and likes trees.','Có đốm hoa đen và thích leo cây.'],['Cheetah','Báo săn','It is slim, with black spots and black tear lines.','Mảnh mai, đốm đen và vệt đen như nước mắt.'],['Spotted Hyena','Linh cẩu đốm','Its back slopes down behind, and it has round ears.','Lưng dốc về sau, tai tròn.']],
 'Grass, Edge',['Wildebeest, zebra, buffalo and other animals','Linh dương đầu bò, ngựa vằn, trâu rừng và thú khác'],['Lions live in family groups called prides. They rest up to 20 hours a day.','Sư tử sống thành nhóm gia đình gọi là bầy. Chúng nghỉ đến 20 giờ mỗi ngày.'],('saf','lion',2),('saf','lion',0)),
('cheetah',1,'Acinonyx jubatus','Cheetah','Báo săn',130,['about 80 cm at the shoulder','vai cao khoảng 80 cm'],50,20,['herd','mound'],[[5.8,11.0],[15.0,18.3]],['morning and afternoon','buổi sáng và buổi chiều'],
 ['Slim, with solid black spots. A black line runs from each eye to the mouth.','Mảnh mai, có đốm đen đặc. Từ mỗi mắt có một vệt đen chạy xuống miệng.'],
 ['On open grass, often on a termite mound to see far. Mostly alone.','Trên đồng cỏ trống, hay đứng trên gò mối để nhìn xa. Phần lớn đi một mình.'],
 ['Vulnerable','Sắp nguy cấp'],[['Leopard','Báo hoa mai','It is heavier, its spots are rings, and it has no tear lines.','Nặng hơn, đốm là hình vòng, không có vệt nước mắt.'],['Serval','Linh miêu đồng cỏ','It is small, with very big ears and a short tail.','Nhỏ, tai rất to, đuôi ngắn.'],['Lion','Sư tử','It has no spots and is much heavier.','Không có đốm và nặng hơn nhiều.']],
 'Grass',["Mostly small antelopes such as Thomson's gazelle",'Chủ yếu là linh dương nhỏ như linh dương Thomson'],['The fastest animal on land: around 100 km an hour, but only for a short time.','Loài thú chạy nhanh nhất trên cạn: khoảng 100 km một giờ, nhưng chỉ trong thời gian ngắn.'],('saf','cheetah',0),None),
('buffalo',1,'Syncerus caffer','African Buffalo','Trâu rừng châu Phi',280,['about 1.5 m at the shoulder','vai cao khoảng 1,5 m'],30,16,['herd'],[[5.5,18.4]],['all day','cả ngày'],
 ['Black-brown and heavy. The thick horns meet on the forehead.','Nâu đen và nặng. Cặp sừng dày nối liền trên trán.'],
 ['In herds on grass, not far from water.','Đi thành đàn trên cỏ, không xa nguồn nước.'],
 ['Near Threatened','Sắp bị đe dọa'],[['Water Buffalo','Trâu nước','Its horns do not meet, and it lives with people in Asia.','Sừng không nối nhau, sống cùng người ở châu Á.'],['Common Wildebeest','Linh dương đầu bò','It is lighter and has a beard.','Nhẹ hơn và có râu.'],['Hippopotamus','Hà mã','It has no horns.','Không có sừng.']],
 'Grass, Edge',['Grass','Cỏ'],['Small birds called oxpeckers ride on its back and eat the ticks.','Những con chim nhỏ gọi là chim bắt rận đậu trên lưng nó và ăn ve.'],('saf','buffalo',5),None),
('hippo',1,'Hippopotamus amphibius','Hippopotamus','Hà mã',350,['about 1.5 m at the shoulder','vai cao khoảng 1,5 m'],35,13,['pool'],[[5.5,18.4]],['all day in the water','cả ngày ở dưới nước'],
 ['Big, round and grey-pink, with a very wide mouth and small ears.','To tròn, màu xám hồng, miệng rất rộng và tai nhỏ.'],
 ['In river pools by day: look for a row of round backs in the water. At night it eats grass on land.','Ban ngày ở vũng sông: hãy tìm một hàng lưng tròn trong nước. Ban đêm nó lên bờ ăn cỏ.'],
 ['Vulnerable','Sắp nguy cấp'],[['Pygmy Hippopotamus','Hà mã lùn','It is much smaller and lives in the forests of West Africa.','Nhỏ hơn nhiều và sống trong rừng Tây Phi.'],['African Buffalo','Trâu rừng châu Phi','It has horns.','Có sừng.'],['White Rhinoceros','Tê giác trắng','It has two horns on the nose.','Có hai sừng trên mũi.']],
 'Lake, Wet',['Grass, at night, up to about 40 kg','Cỏ, vào ban đêm, đến khoảng 40 kg'],['Its skin gives a red-brown liquid that protects it from the sun.','Da nó tiết ra chất lỏng màu nâu đỏ giúp chống nắng.'],('saf','hippo',5),('saf','hippo',0)),
('gazelle',1,'Eudorcas thomsonii',"Thomson's Gazelle",'Linh dương Thomson',100,['about 65 cm at the shoulder','vai cao khoảng 65 cm'],15,15,['herd'],[[5.5,18.4]],['all day','cả ngày'],
 ['Small and light brown, with a broad black band on the side and a white belly.','Nhỏ, màu nâu nhạt, bên sườn có dải đen rộng, bụng trắng.'],
 ['On short grass, in groups. Its tail never stops moving.','Trên cỏ ngắn, đi thành nhóm. Đuôi nó không ngừng ve vẩy.'],
 ['Least Concern','Ít lo ngại'],[["Grant's Gazelle",'Linh dương Grant','It is larger, and white goes up above the tail.','Lớn hơn, màu trắng lên cao quá gốc đuôi.'],['Impala','Linh dương Impala','It is red-brown and has no black band on the side.','Nâu đỏ, bên sườn không có dải đen.'],['Common Wildebeest','Linh dương đầu bò','It is large, grey and bearded.','To lớn, màu xám và có râu.']],
 'Grass',['Short grass and herbs','Cỏ ngắn và cây cỏ nhỏ'],['When danger is near it jumps high with stiff legs. It shows: I am strong, do not follow me.','Khi gặp nguy hiểm, nó nhảy cao với bốn chân thẳng cứng. Như muốn nói: tôi khỏe lắm, đừng đuổi theo.'],('saf','gazelle',3),None),
('warthog',1,'Phacochoerus africanus','Common Warthog','Lợn bướu',120,['about 70 cm at the shoulder','vai cao khoảng 70 cm'],20,14,['herd'],[[6.0,18.2]],['all day','cả ngày'],
 ['Grey and nearly without hair, with a long mane, curved tusks and bumps on the face.','Màu xám, gần như không lông, bờm dài, nanh cong và mặt có bướu.'],
 ['On short grass, often on its front knees. When it runs, the tail stands up.','Trên cỏ ngắn, hay quỳ hai chân trước. Khi chạy, đuôi dựng đứng lên.'],
 ['Least Concern','Ít lo ngại'],[['Bushpig','Lợn bụi','It is hairy and comes out at night.','Nhiều lông và ra ngoài ban đêm.'],['Desert Warthog','Lợn bướu sa mạc','It lives in Somalia and Kenya, and its ears are bent at the tips.','Sống ở Somalia và Kenya, đầu tai cụp lại.'],['African Buffalo','Trâu rừng châu Phi','It is far larger and has horns.','Lớn hơn nhiều và có sừng.']],
 'Grass',['Grass, and roots that it digs up','Cỏ, và rễ cây do nó đào lên'],['It sleeps in old holes of the aardvark, and goes in backwards.','Nó ngủ trong hang cũ của lợn đất, và đi lùi vào hang.'],('saf','warthog',3),None),
('ostrich',0,'Struthio camelus','Common Ostrich','Đà điểu châu Phi',210,['up to about 2.7 m tall','cao đến khoảng 2,7 m'],30,24,['herd'],[[5.5,18.4]],['all day','cả ngày'],
 ['The largest bird. The male is black with white wings and a pink neck, the female is brown.','Loài chim lớn nhất. Con trống màu đen, cánh trắng, cổ hồng; con mái màu nâu.'],
 ['On open grass. It sees you long before you see it.','Trên đồng cỏ trống. Nó thấy bạn từ rất lâu trước khi bạn thấy nó.'],
 ['Least Concern','Ít lo ngại'],[['Somali Ostrich','Đà điểu Somali','Its neck and legs are blue-grey.','Cổ và chân màu xám xanh.'],['Secretarybird','Diều ăn rắn','It is grey and black with a red face, and it can fly.','Màu xám và đen, mặt đỏ, và biết bay.'],['Kori Bustard','Ô tác Kori','It is grey-brown and can fly.','Màu xám nâu và biết bay.']],
 'Grass',['Plants and seeds, sometimes insects','Cây cỏ và hạt, đôi khi côn trùng'],['It cannot fly, but it runs about 70 km an hour. One egg weighs about 1.4 kg.','Nó không biết bay nhưng chạy khoảng 70 km một giờ. Một quả trứng nặng khoảng 1,4 kg.'],('saf','ostrich',2),None),
('secretary',0,'Sagittarius serpentarius','Secretarybird','Diều ăn rắn',130,['about 1.3 m tall','cao khoảng 1,3 m'],40,22,['herd'],[[6.0,18.2]],['all day','cả ngày'],
 ['A bird of prey on long legs: grey, black thighs, red-orange face and long feathers behind the head.','Chim săn mồi có đôi chân dài: màu xám, đùi đen, mặt đỏ cam và túm lông dài sau đầu.'],
 ['It walks alone or two together through the grass, many kilometres a day.','Nó đi một mình hoặc đi đôi qua đồng cỏ, nhiều cây số mỗi ngày.'],
 ['Endangered','Nguy cấp'],[['Grey Crowned Crane','Sếu vương miện xám','It has a golden crown and a red bag at the throat.','Có vương miện vàng và túi đỏ ở cổ họng.'],['Common Ostrich','Đà điểu châu Phi','It is much larger and cannot fly.','Lớn hơn nhiều và không biết bay.'],['African Fish Eagle','Đại bàng cá châu Phi','It has a white head and sits near water.','Đầu trắng và đậu gần nước.']],
 'Grass',['Insects, mice, lizards and snakes','Côn trùng, chuột, thằn lằn và rắn'],['It kills snakes with very fast and hard kicks.','Nó giết rắn bằng những cú đá rất nhanh và mạnh.'],('saf','secretary',5),None),
]
q = lambda s: json.dumps(s, ensure_ascii=False)
pair = lambda p: '[' + ', '.join(q(x) for x in p) + ']'
def credit(who, lic): return f"© {who} ({'CC0' if lic == 'cc0' else 'CC BY'}), iNaturalist"
ascii_ = lambda s: s if all(ord(c) < 0x2e00 for c in s) else None
out, life, cred = [], [], []
for (i, an, sci, en, vi, cm, size, coin, away, per, hours, ht, look, find, iucn, alt, home, eats, know, ph, call) in D:
    hoian = ph[0] == 'ha'
    if ph[1] == 'hung': src, by, link = U/'ha/hung_stilt_bird_12_4.jpg', 'Phung Quang Hung', None
    else:
        m = {'ha': MH, 'saf': M, 'saf2': M2}[ph[0]][ph[1]]; p = m['photos'][ph[2]]; src = U/('ha' if hoian else 'saf')/f'{ph[1]}_{ph[2]}.jpg'; by = credit(ascii_(p['who']) or p['who'], p['lic']); cred.append(f'  {en}: photo {by}, {p["obs"]}')
    tid = {'stilt': 4930}.get(i) or {'ha': MH, 'saf': M, 'saf2': M2}[ph[0]][ph[1]]['tid']
    dst = R/f'assets/photos/{i}.jpg'
    if i == 'mgiraffe': subprocess.run(['convert', str(src), '-resize', '1024x', '(', '-clone', '0', '-resize', '1024x1536!', '-gravity', 'center', '-crop', '1024x683+0+0', '+repage', '-blur', '0x24', '-modulate', '96', ')', '(', '-clone', '0', '-gravity', 'north', '-crop', '1024x1190+0+230', '+repage', '-resize', 'x683', ')', '-delete', '0', '-gravity', 'center', '-composite', '-strip', '-quality', '84', str(dst)], check=True)
    else: subprocess.run(['convert', str(src), '-resize', '1024x683^', '-gravity', 'center', '-extent', '1024x683', '-strip', '-sampling-factor', '4:2:0', '-quality', '82', str(dst)], check=True)
    cb, inc = '', '&[]'
    if call:
        if call[0] == 'ha': f = U/'ha'/call[1]; c = MH['bazz']['calls'][call[2]]
        else: c = M[call[1]]['calls'][call[2]]; f = U/'saf'/c['f']
        subprocess.run(['ffmpeg', '-y', '-v', 'error', '-i', str(f), '-t', '7', '-ac', '1', '-ar', '32000', '-af', 'highpass=f=60,loudnorm=I=-19:TP=-2,afade=t=in:d=0.05,afade=t=out:st=6.4:d=0.6', '-c:a', 'libvorbis', '-q:a', '3', str(R/f'assets/calls/{i}.ogg')], check=True)
        cb = credit(c['who'].split(' (')[0].replace('’', "'"), c['lic']); inc = f'include_bytes!("../assets/calls/{i}.ogg")'; cred.append(f'  {en}: call {cb}, {c["obs"]}')
    mo = [None]*11; wh = [['', '']]*11
    if hoian: mo[9] = month(h[i], h['all'], .25 if i == 'stilt' else .45); wh[9] = when(mo[9])
    else: n = g2['sp']['mgiraffe'] if i == 'mgiraffe' else g['sp'][i]; mo[10] = month(n, g['mammals' if an else 'birds']); wh[10] = when(mo[10])
    ms = ', '.join('NO' if m is None else '[' + ', '.join(str(float(x)) for x in m) + ']' for m in mo)
    out.append(f'''    Sp {{ id: "{i}", animal: {'true' if an else 'false'}, sci: {q(sci)}, name: {pair([en, vi])}, cm: {float(cm)}, size: {pair(size)}, coin: {coin}, away: {float(away)},
        per: &{pair(per)}, hours: &[{', '.join(str([float(x) for x in y]) for y in hours)}], hourt: {pair(ht)},
        look: {pair(look)},
        find: {pair(find)},
        fact: ["", ""], iucn: {pair(iucn)},
        credit: {q(by)}, call_by: {q(cb)}, link: "https://www.inaturalist.org/taxa/{tid}",
        month: [{ms}],
        when: [{', '.join(pair(x) for x in wh)}],
        alt: [{', '.join(pair(x) for x in alt)}],
        photo: include_bytes!("../assets/photos/{i}.jpg"), call: {inc} }},''')
    life.append(f'    Life {{ id: "{i}", home: &[{home}], eats: {pair(eats)}, know: {pair(know)} }},')
# the old birds: an 11th place, with the ones that live in the Serengeti, too
t = (R/'src/data.rs').read_text(); assert '"elephant"' not in t
K = {'lroller': 'lroller', 'starling': 'starling', 'ccrane': 'crowned', 'fisheagle': 'fisheagle'}
head, body = t.split('pub static SPECIES', 1); body, tail = body.split('\n];\n', 1)
new = []
for e in body.split('\n    Sp { id: "'):
    i = e.split('"')[0]
    if 'month: [' in e:
        m = month(g['sp'][K[i]], g['birds']) if i in K else None
        e = re.sub(r'(        month: \[.*)\],\n', lambda x: x.group(1) + (', NO' if m is None else ', ' + str(m)) + '],\n', e, count=1)
        e = re.sub(r'(        when: \[.*)\],\n', lambda x: x.group(1) + ', ' + pair(when(m) if m else ['', '']) + '],\n', e, count=1)
    new.append(e)
t = head.replace('; 10]', '; 11]').replace('Australia, Hoi An', 'Australia, Hoi An, Serengeti') + 'pub static SPECIES' + '\n    Sp { id: "'.join(new).replace('Sp; 65]', 'Sp; 80]') + '\n' + '\n'.join(out) + '\n];\n' + tail
(R/'src/data.rs').write_text(t)
t = (R/'src/hab.rs').read_text(); t = t.replace('[Life; 65]', '[Life; 80]'); a = t.index('pub static LIFE'); z = t.index('\n];', a); t = t[:z] + '\n' + '\n'.join(life) + t[z:]; (R/'src/hab.rs').write_text(t)
(R/'tools/savanna_credits.txt').write_text('\n'.join(cred) + '\n')
print('\n'.join(cred))
