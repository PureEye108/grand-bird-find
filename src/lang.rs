//! The words of the program in English and Vietnamese. The other languages are in more.rs, found by the English text.
//! To add a language: add its name to LANGS and one more text to every line of more.rs (tools/languages).
use crate::more::MORE;
pub const LANGS: [&str; 5] = ["English", "Tiếng Việt", "中文", "日本語", "한국어"];
/// the text in this language; English when a line is missing
pub fn p(l: usize, x: &[&'static str; 2]) -> &'static str {
    if l < 2 || x[0].is_empty() { return x[l.min(1) * (l < 2) as usize]; }
    MORE.binary_search_by(|m| m.0.cmp(x[0])).map_or(x[0], |i| MORE[i].1[l - 2])
}
pub fn comma(l: usize) -> &'static str { if l == 2 || l == 3 { "、" } else { ", " } }
/// every text has all languages (used by the tests)
#[cfg(not(target_arch = "wasm32"))]
pub fn missing() -> Vec<&'static str> { T.iter().chain(F).map(|x| x.1[0]).filter(|e| MORE.binary_search_by(|m| m.0.cmp(e)).is_err()).collect() }
const T: &[(&str, [&str; 2])] = &[
    ("play", ["Start", "Bắt đầu"]), ("what", ["Interactive learning software about real birds", "Phần mềm học tập tương tác về các loài chim có thật"]), ("book", ["Field book", "Sổ chim"]), ("shop", ["Camera shop", "Tiệm máy ảnh"]), ("places", ["Places", "Địa điểm"]), ("settings", ["Settings", "Cài đặt"]),
    ("quit", ["Quit", "Thoát"]), ("back", ["Back", "Quay lại"]), ("next", ["Next", "Tiếp"]), ("go", ["Let's go!", "Lên đường!"]), ("continue", ["Continue", "Tiếp tục"]),
    ("lang_q", ["Choose your language", "Chọn ngôn ngữ"]), ("name_q", ["What is your name?", "Bạn tên gì?"]), ("look_q", ["Who are you?", "Bạn là ai?"]),
    ("person", ["Person", "Nhân vật"]), ("shirt", ["Shirt", "Áo"]), ("pants", ["Trousers", "Quần"]), ("hat", ["Hat", "Mũ"]), ("hatc", ["Hat colour", "Màu mũ"]),
    ("hello", ["You have an old borrowed camera and one dream: to know the wild birds. Listen, find them, stay quiet, take a picture and say the name.",
               "Bạn có một chiếc máy ảnh cũ đi mượn và một ước mơ: hiểu về chim hoang dã. Hãy lắng nghe, tìm chim, giữ yên lặng, chụp ảnh và gọi đúng tên."]),
    ("p0", ["Forest road and coast", "Đường rừng và bờ biển"]), ("p1", ["Beach and river", "Biển và sông"]), ("p2", ["Mountain forest", "Rừng núi"]),
    ("c0", ["Son Tra, Da Nang", "Sơn Trà, Đà Nẵng"]), ("c1", ["Da Nang", "Đà Nẵng"]), ("c2", ["Bach Ma, Hue", "Bạch Mã, Huế"]),
    ("d0", ["A quiet road between evergreen forest and the sea.", "Con đường yên tĩnh giữa rừng thường xanh và biển."]),
    ("d1", ["Sand, palms, a park and the river bank.", "Bãi cát, hàng dừa, công viên và bờ sông."]),
    ("d2", ["A path in the cool, misty forest.", "Lối mòn trong rừng mát và mờ sương."]),
    ("p3", ["Marsh of cranes", "Đầm lầy của sếu"]), ("c3", ["Keoladeo, India", "Keoladeo, Ấn Độ"]), ("d3", ["Shallow water, acacia trees and thousands of birds.", "Nước nông, cây keo và hàng nghìn con chim."]),
    ("p4", ["Lake and savanna", "Hồ và thảo nguyên"]), ("c4", ["Lake Nakuru, Kenya", "Hồ Nakuru, Kenya"]), ("d4", ["A salty lake, yellow grass and flat trees.", "Hồ nước mặn, cỏ vàng và những cây tán phẳng."]),
    ("p5", ["Cloud forest", "Rừng mây"]), ("c5", ["Monteverde, Costa Rica", "Monteverde, Costa Rica"]), ("d5", ["Mist, moss and the bird with the longest feathers.", "Sương mù, rêu và loài chim có bộ lông dài nhất nơi đây."]),
    ("p6", ["Island of sea birds", "Đảo chim biển"]), ("c6", ["Isle of May, Scotland", "Đảo May, Scotland"]), ("d6", ["Steep cliffs full of nests from April to August.", "Vách đá dựng đầy tổ chim từ tháng 4 đến tháng 8."]),
    ("p7", ["Snow and cranes", "Tuyết và sếu"]), ("c7", ["Kushiro, Japan", "Kushiro, Nhật Bản"]), ("d7", ["A river without ice, white fields and quiet woods.", "Dòng sông không đóng băng, cánh đồng trắng và rừng yên tĩnh."]),
    ("p8", ["Rainforest creek", "Lạch rừng mưa"]), ("c8", ["Daintree, Australia", "Daintree, Úc"]), ("d8", ["One of the oldest rainforests. Somebody big walks here.", "Một trong những rừng mưa cổ nhất. Có ai đó to lớn đi ở đây."]),
    ("season", ["Most birds are here in this season. It is now", "Mùa này có nhiều chim nhất. Bây giờ là"]), ("i4t", ["Birds of seven other countries", "Chim của bảy nước khác"]), ("madeup", ["The shape of this land is made up. The habitats and the birds are real.", "Hình dạng vùng đất này là tưởng tượng. Sinh cảnh và các loài chim là thật."]),
    ("ticket", ["Ticket", "Vé"]), ("here", ["You are here", "Bạn ở đây"]), ("travel", ["Go there", "Đến đó"]), ("species", ["species", "loài"]),
    ("k_walk", ["W A S D  walk    R or Shift  run    Space  jump    1 2 3  stand, crouch, lie    B  bicycle    E  use", "W A S D  đi    R hoặc Shift  chạy    Phím cách  nhảy    1 2 3  đứng, cúi, nằm    B  xe đạp    E  dùng"]),
    ("k_cam", ["Right mouse  camera    F  binoculars    M  map    J  missions    Tab  field book    Esc  menu", "Chuột phải  máy ảnh    F  ống nhòm    M  bản đồ    J  nhiệm vụ    Tab  sổ chim    Esc  menu"]),
    ("k_row", ["W  paddle    S  back    A D  turn    E  at the bank: get off", "W  chèo tới    S  lùi    A D  quay    E  gần bờ: lên bờ"]), ("e_boat", ["Talk to Rau about a boat", "Hỏi chú Rau về thuyền"]), ("e_row", ["Get into the basket boat", "Lên thuyền thúng"]), ("p10", ["The great plain", "Đồng bằng lớn"]), ("c10", ["Serengeti, Tanzania", "Serengeti, Tanzania"]), ("d10", ["Big animals on yellow grass. You see them from the car.", "Thú lớn trên cỏ vàng. Bạn ngắm chúng từ trên xe."]), ("madeup9", ["The island has the real shape of An Hoi in Hoi An. Houses and fields on it are made up. (Map: OpenStreetMap)", "Hòn đảo có hình dạng thật của cồn An Hội ở Hội An. Nhà và ruộng trên đó là tưởng tượng. (Bản đồ: OpenStreetMap)"]), ("p9", ["Old town and river", "Phố cổ và dòng sông"]), ("c9", ["Hoi An", "Hội An"]), ("d9", ["Yellow houses, rice fields and palms in the water. By boat you come close.", "Nhà vàng, ruộng lúa và dừa nước. Đi thuyền thì đến gần chim hơn."]),
    ("k_seat", ["Your hands are free:  right mouse  camera    F  binoculars    E  get off", "Bạn rảnh tay:  chuột phải  máy ảnh    F  ống nhòm    E  xuống xe"]), ("k_park", ["You stand still:  right mouse  camera    F  binoculars", "Xe đang đứng yên:  chuột phải  máy ảnh    F  ống nhòm"]), ("stopfirst", ["Stop first. Then you can take photos from the seat.", "Dừng xe đã. Rồi bạn có thể ngồi trên xe chụp ảnh."]),
    ("k_drive", ["W  drive    S  brake and back    A D  steer    E  get off", "W  chạy    S  phanh và lùi    A D  lái    E  xuống xe"]),
    ("k_shoot", ["Left mouse  photo    Wheel  zoom    Shift  hold your breath", "Chuột trái  chụp    Con lăn  zoom    Shift  nín thở"]),
    ("k_bino", ["Turn slowly to search    Wheel  wide or near    Right mouse  camera    F  put away", "Xoay chậm để tìm    Con lăn  rộng hoặc gần    Chuột phải  máy ảnh    F  cất đi"]),
    ("look_for", ["Look for", "Hãy tìm"]), ("call", ["A call", "Tiếng chim"]), ("near", ["near", "gần"]), ("far", ["far", "xa"]),
    ("nobird", ["No bird in this picture", "Không có con chim nào trong ảnh"]), ("hidden", ["The bird is hidden", "Con chim bị che khuất"]), ("flew", ["It flew away. Go slowly, crouch.", "Chim bay mất rồi. Hãy đi chậm và cúi thấp."]),
    ("toofar", ["Too small: go nearer or zoom", "Nhỏ quá: lại gần hơn hoặc zoom"]),
    ("sleep", ["It is night. The birds sleep. Rest until morning in the menu (Esc), or look for night animals with the red lamp.", "Trời tối rồi, chim đã ngủ. Nghỉ đến sáng trong menu (Esc), hoặc tìm thú đêm bằng đèn đỏ."]),
    ("which", ["Which one is it?", "Đây là loài nào?"]), ("yes", ["Yes!", "Đúng rồi!"]), ("no", ["Not quite.", "Chưa đúng."]), ("itis", ["It is", "Đây là"]), ("notthis", ["That one is different:", "Loài kia khác ở chỗ:"]),
    ("s_size", ["Big in the picture", "Đủ lớn trong ảnh"]), ("s_sharp", ["Sharp", "Rõ nét"]), ("s_open", ["In the open", "Không bị che"]), ("s_light", ["Good light", "Ánh sáng vừa đủ"]), ("bright", ["Too bright", "Quá sáng"]), ("dark", ["Too dark", "Quá tối"]), ("good", ["Good light", "Vừa đủ sáng"]),
    ("autom", ["Auto   (G = your own settings)", "Tự động   (G = tự chỉnh)"]), ("cam0", ["Shutter", "Tốc độ"]), ("cam1", ["Aperture", "Khẩu độ"]), ("cam2", ["ISO", "ISO"]),
    ("jump", ["Jump", "Nhảy"]), ("realphoto2", ["Real photo", "Ảnh thật"]), ("yourphoto", ["Your photo", "Ảnh của bạn"]), ("realphoto", ["Photo", "Ảnh"]), ("callby", ["Call", "Tiếng"]), ("listen", ["Listen", "Nghe"]), ("more", ["Read more", "Đọc thêm"]),
    ("size", ["Size", "Kích thước"]), ("home", ["Where", "Nơi sống"]), ("months", ["Months", "Tháng"]), ("hours", ["Hours", "Giờ"]), ("status", ["Status", "Bảo tồn"]), ("looks", ["Looks", "Đặc điểm"]), ("know", ["Fun fact", "Thú vị"]),
    ("notyet", ["Not found yet", "Chưa tìm thấy"]), ("found", ["found", "đã tìm thấy"]),
    ("lenses", ["Lenses", "Ống kính"]), ("binos", ["Binoculars", "Ống nhòm"]), ("buy", ["Buy", "Mua"]), ("use", ["Use", "Dùng"]), ("inuse", ["In use", "Đang dùng"]), ("coinnote", ["1 bird coin = 10 US$ of the real price", "1 xu chim = 10 US$ giá thật"]),
    ("music", ["Music", "Nhạc"]), ("sound", ["Sounds", "Âm thanh"]), ("mouse", ["Mouse speed", "Tốc độ chuột"]), ("quality", ["Picture quality", "Chất lượng hình"]), ("auto", ["Auto", "Tự động"]), ("high", ["High", "Cao"]), ("low", ["Fast", "Nhanh"]),
    ("help", ["Help marks", "Dấu trợ giúp"]), ("on", ["On", "Bật"]), ("off", ["Off", "Tắt"]), ("full", ["Full screen", "Toàn màn hình"]), ("language", ["Language", "Ngôn ngữ"]), ("person2", ["Name and clothes", "Tên và quần áo"]),
    ("rest", ["Rest until", "Nghỉ đến"]), ("morning", ["Morning", "Sáng"]), ("afternoon", ["Afternoon", "Chiều"]), ("night", ["Night", "Tối"]), ("month", ["Month", "Tháng"]),
    ("i1t", ["Welcome", "Chào mừng"]),
    ("i1a", ["You live in Da Nang, between the sea, the city and the forest. Every morning the birds call, but most people walk past and do not look up.", "Bạn sống ở Đà Nẵng, giữa biển, thành phố và rừng. Sáng nào chim cũng gọi, nhưng phần lớn mọi người đi qua mà không ngước nhìn."]),
    ("i1b", ["You want to know them all. A friend lends you an old camera and says: \"Go slowly. Learn their names. Do them no harm.\"", "Bạn muốn biết hết các loài chim. Một người bạn cho mượn chiếc máy ảnh cũ và dặn: \"Hãy đi chậm. Học tên của chúng. Đừng làm hại chúng.\""]),
    ("i2t", ["How it goes", "Cách làm"]),
    ("s1", ["Listen", "Lắng nghe"]), ("s1x", ["A call tells you which way to go.", "Tiếng chim chỉ cho bạn hướng đi."]),
    ("s2", ["Go quietly", "Đi thật khẽ"]), ("s2x", ["Crouch. Birds fly away if you run or come too close.", "Cúi thấp. Chim bay đi nếu bạn chạy hoặc đến quá gần."]),
    ("s3", ["Take the photo", "Chụp ảnh"]), ("s3x", ["Big, sharp and in the open gives three stars.", "Lớn, rõ và không bị che thì được ba sao."]),
    ("s4", ["Say its name", "Gọi đúng tên"]), ("s4x", ["Then you get bird coins for lenses and new places.", "Rồi bạn nhận xu chim để mua ống kính và đi nơi mới."]),
    ("i3t", ["Birds and animals you can find", "Các loài chim và thú bạn có thể gặp"]),
    ("brief", ["You can find these here now", "Bây giờ ở đây có thể gặp"]), ("others", ["Other species come in other months and at other hours.", "Các loài khác đến vào tháng khác và giờ khác."]),
    ("missions", ["Missions", "Nhiệm vụ"]), ("mission", ["Mission", "Nhiệm vụ"]), ("map", ["Map", "Bản đồ"]), ("mdone", ["Mission complete!", "Hoàn thành nhiệm vụ!"]), ("mnext", ["Next mission", "Nhiệm vụ tiếp theo"]),
    ("mtravel", ["This is in another place: drive to the end of the road, or open Places in the menu.", "Nơi này ở chỗ khác: lái xe đến cuối đường, hoặc mở Địa điểm trong menu."]),
    ("mall", ["All missions are done. The birds thank you. Go out, look, and show somebody else.", "Mọi nhiệm vụ đã xong. Các loài chim cảm ơn bạn. Hãy ra ngoài, ngắm chim và chỉ cho người khác."]),
    ("pay_3", ["You have 3 stars already: 1 coin for the effort", "Bạn đã có 3 sao: 1 xu cho công sức"]), ("pay_up", ["Better than your last photo!", "Đẹp hơn ảnh trước!"]), ("pay_same", ["A better photo gives more coins", "Ảnh đẹp hơn sẽ được nhiều xu hơn"]),
    ("auto_s", ["AUTO", "TỰ ĐỘNG"]), ("man_s", ["MANUAL", "CHỈNH TAY"]),
    ("real_map", ["This is the real map of Son Tra: its coast, hills, streams and main roads. 1 metre here is 10 metres outside.", "Đây là bản đồ thật của Sơn Trà: bờ biển, núi, suối và các đường chính. 1 mét ở đây là 10 mét ngoài đời."]),
    ("ap_on", ["AUTOPILOT", "TỰ LÁI"]), ("ap_how", ["M  map, click on a place = autopilot", "M  bản đồ, bấm vào một nơi = tự lái"]), ("ap_how_t", ["Small map, touch a place = autopilot", "Bản đồ nhỏ, chạm một nơi = tự lái"]),
    ("ap_click", ["Click on a place: the autopilot drives you there", "Bấm vào một nơi: xe tự lái đến đó"]), ("ap_mis", ["Autopilot to the mission", "Tự lái đến nhiệm vụ"]),
    ("ap_off", ["Autopilot off. You drive.", "Tắt tự lái. Bạn lái xe."]), ("ap_there", ["You are there. E = get off", "Đã đến nơi. E = xuống xe"]),
    ("map_t", ["The numbers show the habitats. Each bird lives only in its own.", "Các số cho biết sinh cảnh. Mỗi loài chỉ sống ở nơi của mình."]),
    ("habitat", ["Habitat", "Sinh cảnh"]), ("eats", ["Eats", "Thức ăn"]), ("lookfor2", ["You may meet", "Có thể gặp"]), ("tapcard", ["Click on a bird to read more about it.", "Bấm vào một con chim để đọc thêm."]),
    ("hab_t", ["Where birds live", "Nơi chim sống"]),
    ("school", ["Bird school", "Trường học chim"]), ("school_t", ["Welcome! Which lesson would you like to hear again?", "Chào mừng! Bạn muốn nghe lại bài nào?"]), ("question", ["Question", "Câu hỏi"]), ("tryagain", ["Not quite. Try again.", "Chưa đúng. Thử lại nhé."]),
    ("mv_t", ["Three ways to move, and four keys", "Ba cách di chuyển và bốn phím"]),
    ("pose0", ["Walk", "Đi"]), ("pose1", ["Crouch", "Cúi thấp"]), ("pose2", ["Lie and crawl", "Nằm và bò"]), ("pose3s", ["Run", "Chạy"]), ("pose0s", ["Walk", "Đi"]), ("pose1s", ["Crouch", "Cúi"]), ("pose2s", ["Crawl", "Bò"]),
    ("pose0x", ["Fast enough for the road. Birds see you from far away.", "Đủ nhanh để đi đường. Chim thấy bạn từ xa."]),
    ("pose1x", ["Slower and smaller. You come nearer, and the camera shakes less.", "Chậm và nhỏ hơn. Bạn lại gần hơn, máy ảnh ít rung hơn."]),
    ("pose2x", ["Flat on the ground, very slow. Best for shy birds on open sand and mud.", "Nằm sát đất, rất chậm. Tốt nhất với chim nhát trên cát và bùn trống."]),
    ("key0", ["Map: where you are and which birds live where.", "Bản đồ: bạn đang ở đâu và chim nào sống ở đâu."]), ("key1", ["Missions: what to do next.", "Nhiệm vụ: việc cần làm tiếp theo."]),
    ("key2", ["Get on a scooter or a jeep, pick something up, open a door.", "Lên xe máy hoặc xe jeep, nhặt đồ, mở cửa."]), ("key3", ["Binoculars: look far without going near.", "Ống nhòm: nhìn xa mà không cần lại gần."]),
    ("e_scooter", ["Get on the scooter", "Lên xe máy"]), ("e_jeep", ["Get into the jeep", "Lên xe jeep"]), ("e_leave", ["Get off", "Xuống xe"]), ("e_trash", ["Pick it up", "Nhặt lên"]), ("e_snare", ["Note the place for the rangers", "Ghi lại vị trí cho kiểm lâm"]), ("e_school", ["Go into the school", "Vào trường"]), ("e_road", ["Travel to another place", "Đi đến nơi khác"]),
    ("snare_ok", ["Noted. The forest rangers will take it away.", "Đã ghi lại. Kiểm lâm sẽ đến gỡ bẫy."]),
    ("ht0", ["Walk. Move the mouse to look around.", "Đi. Di chuột để nhìn xung quanh."]), ("ht1", ["2 = crouch, 3 = lie down, 1 = stand up. Try all three.", "2 = cúi, 3 = nằm, 1 = đứng dậy. Thử cả ba nhé."]), ("ht2", ["Look through the binoculars, turn the wheel. Press F again to put them away.", "Nhìn qua ống nhòm, xoay con lăn. Bấm F lần nữa để cất đi."]),
    ("ht3", ["Hold the right mouse button: your camera. Turn the wheel to zoom.", "Giữ chuột phải: máy ảnh của bạn. Lăn chuột để zoom."]), ("ht4", ["Open the map and see where birds live.", "Mở bản đồ và xem chim sống ở đâu."]), ("ht5", ["A scooter stands beside the road. Go to it and get on.", "Có một chiếc xe máy bên đường. Hãy đến và lên xe."]),
    ("ht6", ["W drives, A and D steer, S brakes.", "W để chạy, A và D để lái, S để phanh."]), ("ht7", ["Stop and get off. Walk the last part slowly and quietly.", "Dừng lại và xuống xe. Đi bộ đoạn cuối thật chậm và nhẹ nhàng."]), ("ht8", ["J shows your missions, H hides the help. Now find your first bird!", "J xem nhiệm vụ, H tắt trợ giúp. Giờ hãy tìm con chim đầu tiên!"]),
    ("music_on", ["Music on", "Bật nhạc"]), ("music_off", ["Music off   (N = on)", "Tắt nhạc   (N = bật)"]), ("sound_on", ["Sounds on", "Bật âm thanh"]), ("sound_off", ["Sounds off   (K = on)", "Tắt âm thanh   (K = bật)"]),
    ("skip", ["Skip", "Bỏ qua"]), ("intro", ["Introduction", "Giới thiệu"]), ("flute", ["Flute", "Sáo"]),
    ("loading", ["The forest wakes up...", "Khu rừng đang thức dậy..."]), ("lens_all", ["Ticket bought!", "Đã mua vé!"]), ("poor", ["Not enough bird coins yet", "Chưa đủ xu chim"]),
    ("tip1", ["Walk along the road and listen. A sign at the edge shows where a call comes from.", "Đi dọc con đường và lắng nghe. Dấu ở mép màn hình chỉ hướng tiếng chim."]),
    ("tip2", ["You see a bird! Go slowly, press 2 or 3 to go low, then hold the right mouse button.", "Bạn thấy chim rồi! Đi chậm, bấm 2 hoặc 3 để hạ thấp, rồi giữ chuột phải."]),
    ("tip3", ["Turn the wheel to zoom. When the bird is big and still, click left.", "Lăn chuột để zoom. Khi chim lớn và đứng yên, bấm chuột trái."]),
    ("first", ["New species!", "Loài mới!"]), ("again", ["Seen before", "Đã gặp rồi"]), ("photo_of", ["photos", "ảnh"]),
    ("m1", ["January", "Tháng 1"]), ("m2", ["February", "Tháng 2"]), ("m3", ["March", "Tháng 3"]), ("m4", ["April", "Tháng 4"]), ("m5", ["May", "Tháng 5"]), ("m6", ["June", "Tháng 6"]),
    ("m7", ["July", "Tháng 7"]), ("m8", ["August", "Tháng 8"]), ("m9", ["September", "Tháng 9"]), ("m10", ["October", "Tháng 10"]), ("m11", ["November", "Tháng 11"]), ("m12", ["December", "Tháng 12"]),
];
/// other words where fingers are used instead of mouse and keys
const F: &[(&str, [&str; 2])] = &[
    ("ht0", ["Walk with your left thumb. Turn with the right one.", "Đi bằng ngón cái trái. Xoay bằng ngón cái phải."]),
    ("ht1", ["Touch the small people: crouch, lie down, stand up. Try all three.", "Chạm vào các hình người: cúi, nằm, đứng dậy. Thử cả ba nhé."]),
    ("ht2", ["Look through the binoculars, try + and -. Touch the button again to put them away.", "Nhìn qua ống nhòm, thử + và -. Chạm lần nữa để cất đi."]),
    ("ht3", ["Touch the camera. + and - zoom, the big button takes the photo.", "Chạm vào máy ảnh. + và - để zoom, nút to để chụp."]),
    ("ht4", ["Touch the small map and see where birds live.", "Chạm vào bản đồ nhỏ và xem chim sống ở đâu."]),
    ("ht6", ["Left thumb: up drives, down brakes, to the sides steers.", "Ngón cái trái: lên để chạy, xuống để phanh, sang bên để lái."]),
    ("ht8", ["Touch the mission card to see all missions. Now find your first bird!", "Chạm vào thẻ nhiệm vụ để xem tất cả. Giờ hãy tìm con chim đầu tiên!"]),
    ("tip2", ["You see a bird! Go slowly, go low, then touch the camera.", "Bạn thấy chim rồi! Đi chậm, hạ thấp, rồi chạm vào máy ảnh."]),
    ("tip3", ["Zoom with +. When the bird is big and still, touch the big button.", "Zoom bằng +. Khi chim lớn và đứng yên, chạm vào nút to."]),
    ("sleep", ["It is night. The birds sleep. Rest until morning in the menu, or look for night animals with the red lamp.", "Trời tối rồi, chim đã ngủ. Nghỉ đến sáng trong menu, hoặc tìm thú đêm bằng đèn đỏ."]),
    ("autom", ["Auto   (touch here = your own settings)", "Tự động   (chạm vào đây = tự chỉnh)"]),
    ("music_off", ["Music off", "Tắt nhạc"]), ("sound_off", ["Sounds off", "Tắt âm thanh"]),
    ("tapcard", ["Touch a bird to read more about it.", "Chạm vào một con chim để đọc thêm."]),
    ("mv_t", ["Three ways to move, and four buttons", "Ba cách di chuyển và bốn nút"]), ("mouse", ["Turning speed", "Tốc độ xoay"]),
];
pub fn t(l: usize, k: &str) -> &'static str { if crate::plat::touch() { if let Some(x) = F.iter().find(|x| x.0 == k) { return p(l, &x.1); } } T.iter().find(|x| x.0 == k).map_or("?", |x| p(l, &x.1)) }

/// language of the computer
pub fn system() -> usize {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" { fn GetUserDefaultUILanguage() -> u16; }
        return match unsafe { GetUserDefaultUILanguage() } & 0x3ff { 0x2a => 1, 0x04 => 2, 0x11 => 3, 0x12 => 4, _ => 0 };
    }
    #[cfg(target_arch = "wasm32")]
    { return crate::plat::lang().min(LANGS.len() - 1); }
    #[cfg(not(any(windows, target_arch = "wasm32")))]
    { let v = std::env::var("LANG").unwrap_or_default(); ["vi", "zh", "ja", "ko"].iter().position(|x| v.starts_with(x)).map_or(0, |i| i + 1) }
}
