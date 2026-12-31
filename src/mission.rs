//! The missions and the lessons of the bird school.
use crate::hab::Hab::{self, *};

pub enum Goal {
    /// photos of so many different species
    Species(u32),
    School(usize),
    Trash(u32),
    Snare(u32),
    /// so many species in one of these habitats
    In(&'static [Hab], u32),
    /// a three star photo while lying on the ground
    Low,
    /// species before eight o'clock
    Dawn(u32),
    One(&'static [&'static str]),
    Book(u32),
    /// birds found with the binoculars
    Spot(u32),
    /// three star photos with your own settings
    Manual(u32),
    /// sharp photos of birds in flight
    Flight(u32),
}
pub struct Mission { pub name: [&'static str; 2], pub goal: [&'static str; 2], pub why: [&'static str; 2], pub what: Goal, pub coins: i32, pub place: Option<usize> }
pub const TRASH: u32 = 8;
pub const SNARES: u32 = 5;
pub static MISSIONS: [Mission; 25] = [
    Mission { name: ["First birds", "Những con chim đầu tiên"], goal: ["Take photos of 3 different birds", "Chụp ảnh 3 loài chim khác nhau"], what: Goal::Species(3), coins: 20, place: None,
        why: ["Walk slowly, listen, and look at wires, bush tops and flowers. Every bird you name gives bird coins.", "Đi chậm, lắng nghe, nhìn dây điện, ngọn bụi và hoa. Mỗi con chim gọi đúng tên cho bạn xu chim."] },
    Mission { name: ["To the bird school", "Đến trường học chim"], goal: ["Drive to the bird school and take the first lesson", "Lái xe đến trường học chim và học bài đầu tiên"], what: Goal::School(0), coins: 30, place: Some(0),
        why: ["The school stands at the foot of the mountain, beside the road to the Bamboo Garden. Follow the red points on the small map.", "Trường nằm dưới chân núi, bên đường lên Vườn Tre. Đi theo các chấm đỏ trên bản đồ nhỏ."] },
    Mission { name: ["A friend of nature", "Người bạn của thiên nhiên"], goal: ["Learn at the school how to protect birds while you look for them", "Học ở trường cách bảo vệ chim khi đi tìm chim"], what: Goal::School(1), coins: 30, place: Some(0),
        why: ["A good photo is never more important than the bird.", "Một bức ảnh đẹp không bao giờ quan trọng hơn con chim."] },
    Mission { name: ["Far eyes", "Đôi mắt nhìn xa"], goal: ["Find 3 birds with the binoculars", "Tìm 3 con chim bằng ống nhòm"], what: Goal::Spot(3), coins: 20, place: None,
        why: ["Press F and search slowly. Yellow rings show where birds sit, the wheel brings them near. Rest on a bird for a moment: it gets a mark, also on the map. So you find birds without frightening them.", "Bấm F và tìm thật chậm. Vòng vàng cho biết chỗ chim đậu, con lăn kéo chúng lại gần. Dừng lại ở con chim một lát: nó được đánh dấu, cả trên bản đồ. Nhờ vậy bạn tìm thấy chim mà không làm chúng sợ."] },
    Mission { name: ["Clean the beach", "Dọn sạch bãi biển"], goal: ["Pick up 8 pieces of rubbish on Son Tra Beach", "Nhặt 8 mẩu rác trên bãi biển Sơn Trà"], what: Goal::Trash(TRASH), coins: 30, place: Some(0),
        why: ["Birds and turtles eat plastic by mistake, and old lines catch their legs.", "Chim và rùa ăn nhầm nhựa, còn dây câu cũ quấn vào chân chúng."] },
    Mission { name: ["Where the land meets the sea", "Nơi đất gặp biển"], goal: ["Take photos of 2 species on the beach, the rocks or at the mouth of the stream", "Chụp 2 loài trên bãi cát, bờ đá hoặc cửa suối"], what: Goal::In(&[Sand, Rocks, Wet], 2), coins: 40, place: Some(0),
        why: ["Shore birds live only here. In the forest you can look for them all day and find none.", "Chim ven bờ chỉ sống ở đây. Trong rừng, bạn tìm cả ngày cũng không thấy."] },
    Mission { name: ["Low and quiet", "Thấp và lặng"], goal: ["Take a photo with 3 stars while you lie on the ground", "Chụp một ảnh 3 sao khi đang nằm sát đất"], what: Goal::Low, coins: 30, place: None,
        why: ["A person lying down looks small and calm. Birds let you come nearer. Press 3 to lie down.", "Người nằm xuống trông nhỏ và hiền. Chim để bạn lại gần hơn. Bấm 3 để nằm xuống."] },
    Mission { name: ["How a camera works", "Máy ảnh hoạt động thế nào"], goal: ["Go to the school and learn about shutter, aperture and ISO", "Đến trường học về tốc độ, khẩu độ và ISO"], what: Goal::School(3), coins: 30, place: Some(0),
        why: ["Until now the camera did the thinking. Now it is your turn.", "Từ trước đến nay máy ảnh nghĩ thay bạn. Giờ đến lượt bạn."] },
    Mission { name: ["Your own settings", "Tự chỉnh máy"], goal: ["Take 3 photos with 3 stars in manual mode", "Chụp 3 ảnh 3 sao ở chế độ chỉnh tay"], what: Goal::Manual(3), coins: 60, place: None,
        why: ["In the camera: G = auto or manual, arrows left and right choose, arrows up and down change. Bring the mark of the light meter to the middle.", "Trong máy ảnh: G = tự động hoặc chỉnh tay, mũi tên trái phải để chọn, mũi tên lên xuống để đổi. Đưa vạch đo sáng vào giữa."] },
    Mission { name: ["The wire traps", "Những chiếc bẫy dây"], goal: ["Find 5 wire traps beside the trail above the Bamboo Garden", "Tìm 5 chiếc bẫy dây bên đường mòn phía trên Vườn Tre"], what: Goal::Snare(SNARES), coins: 40, place: Some(0),
        why: ["Traps catch every animal that passes. In real life do not touch them: note the place and tell the forest rangers.", "Bẫy bắt mọi con vật đi qua. Ngoài đời, đừng chạm vào: hãy ghi lại vị trí và báo kiểm lâm."] },
    Mission { name: ["The choir at dawn", "Dàn hợp xướng bình minh"], goal: ["Take photos of 4 species between 5 and 8 o'clock in the morning", "Chụp 4 loài trong khoảng 5 đến 8 giờ sáng"], what: Goal::Dawn(4), coins: 40, place: None,
        why: ["Most birds sing and feed early. Rest until morning in the menu (Esc).", "Phần lớn chim hót và kiếm ăn từ sớm. Nghỉ đến sáng trong menu (Esc)."] },
    Mission { name: ["Birds of the city", "Chim trong thành phố"], goal: ["Go to Da Nang and take photos of 4 species", "Đến Đà Nẵng và chụp 4 loài"], what: Goal::Species(4), coins: 50, place: Some(1),
        why: ["Your ticket is paid. Parks, the river and the beach have their own birds.", "Vé của bạn đã được trả. Công viên, sông và biển có những loài chim riêng."] },
    Mission { name: ["Patience at the wetland", "Kiên nhẫn ở đất ngập nước"], goal: ["Take photos of 3 species in the wetland or on the river bank", "Chụp 3 loài ở đất ngập nước hoặc bờ sông"], what: Goal::In(&[Wet, River], 3), coins: 50, place: Some(1),
        why: ["Many people think wet land is useless. For birds it is a full table.", "Nhiều người nghĩ đất ngập nước là vô ích. Với chim, đó là bàn ăn đầy."] },
    Mission { name: ["Guests from the north", "Những vị khách phương bắc"], goal: ["Take a photo of a winter guest: Brown Shrike, Siberian Rubythroat or Grey Wagtail", "Chụp một vị khách mùa đông: Bách thanh nâu, Oanh cổ đỏ hoặc Chìa vôi xám"], what: Goal::One(&["shrike", "ruby", "gwag"]), coins: 50, place: None,
        why: ["They fly here every winter from colder lands. Choose a winter month in the menu (Esc).", "Mỗi mùa đông chúng bay đến đây từ xứ lạnh. Chọn một tháng mùa đông trong menu (Esc)."] },
    Mission { name: ["Wings", "Đôi cánh"], goal: ["Take 2 sharp photos of birds in flight", "Chụp 2 ảnh rõ nét chim đang bay"], what: Goal::Flight(2), coins: 90, place: None,
        why: ["The hardest photo. Manual mode, 1/1600 or faster, and turn with the bird. Start with the sea eagle over the coast, or a bee-eater that flies out from its branch and comes back.", "Bức ảnh khó nhất. Chỉnh tay, 1/1600 hoặc nhanh hơn, và xoay máy theo chim. Hãy bắt đầu với đại bàng biển trên bờ biển, hoặc trảu bay ra từ cành rồi quay về."] },
    Mission { name: ["Into the clouds", "Vào trong mây"], goal: ["Go to Bach Ma and take a photo of the Red-headed Trogon", "Đến Bạch Mã và chụp Nuốc bụng đỏ"], what: Goal::One(&["rtrogon"]), coins: 80, place: Some(2),
        why: ["Your ticket is paid. It sits still in the shade at middle height. Look slowly.", "Vé của bạn đã được trả. Nó đậu yên trong bóng râm ở tầng giữa. Hãy nhìn thật chậm."] },
    Mission { name: ["The red lamp", "Ngọn đèn đỏ"], goal: ["Find the Pygmy Slow Loris at night in the forest of Son Tra", "Tìm Cu li nhỏ vào ban đêm trong rừng Sơn Trà"], what: Goal::One(&["loris"]), coins: 80, place: Some(0),
        why: ["White light hurts its eyes, so we use a red lamp. Rest until night in the menu (Esc).", "Ánh sáng trắng làm hại mắt nó, nên ta dùng đèn đỏ. Nghỉ đến tối trong menu (Esc)."] },
    Mission { name: ["The tallest bird", "Loài chim cao nhất"], goal: ["Fly to India and take a photo of the Sarus Crane", "Bay đến Ấn Độ và chụp Sếu đầu đỏ"], what: Goal::One(&["sarus"]), coins: 80, place: Some(3),
        why: ["Your ticket is paid. It walks in open marsh, often two together. It sees far: come slowly and low.", "Vé của bạn đã được trả. Nó đi trong đầm trống, thường đi đôi. Nó nhìn rất xa: hãy đến thật chậm và thấp."] },
    Mission { name: ["Morning in the savanna", "Buổi sáng trên thảo nguyên"], goal: ["Fly to Kenya and take photos of 4 species", "Bay đến Kenya và chụp 4 loài"], what: Goal::Species(4), coins: 80, place: Some(4),
        why: ["Your ticket is paid. Look at the pink line in the water, at the tops of dead trees and at the ground under the acacias.", "Vé của bạn đã được trả. Hãy nhìn vệt hồng trên mặt nước, ngọn cây khô và mặt đất dưới gốc keo."] },
    Mission { name: ["The city on the cliff", "Thành phố trên vách đá"], goal: ["Fly to Scotland and take photos of 3 species on the sea cliff", "Bay đến Scotland và chụp 3 loài trên vách đá biển"], what: Goal::In(&[Cliff], 3), coins: 90, place: Some(6),
        why: ["Your ticket is paid. Every ledge belongs to somebody. The birds are here in spring and summer; in winter they live on the open sea.", "Vé của bạn đã được trả. Mỗi gờ đá đều có chủ. Chim ở đây vào mùa xuân và mùa hè; mùa đông chúng sống ngoài khơi."] },
    Mission { name: ["The long green feathers", "Bộ lông xanh dài"], goal: ["Fly to Costa Rica and take a photo of the Resplendent Quetzal", "Bay đến Costa Rica và chụp Nuốc nữ hoàng"], what: Goal::One(&["quetzal"]), coins: 110, place: Some(5),
        why: ["Your ticket is paid. It sits still at middle height in the cloud forest. Look for the red belly and the feathers that move in the wind.", "Vé của bạn đã được trả. Nó đậu yên ở tầng giữa trong rừng mây. Hãy tìm cái bụng đỏ và bộ lông bay trong gió."] },
    Mission { name: ["Dancers in the snow", "Vũ công trong tuyết"], goal: ["Fly to Japan and take a photo of the Red-crowned Crane", "Bay đến Nhật Bản và chụp Sếu Nhật Bản"], what: Goal::One(&["redcrane"]), coins: 100, place: Some(7),
        why: ["Your ticket is paid. Walk along the river that does not freeze. White birds on white snow: look for the black necks.", "Vé của bạn đã được trả. Hãy đi dọc dòng sông không đóng băng. Chim trắng trên tuyết trắng: hãy tìm những chiếc cổ đen."] },
    Mission { name: ["The bird with a helmet", "Con chim đội mũ"], goal: ["Fly to Australia and take a photo of the Southern Cassowary", "Bay đến Úc và chụp Đà điểu đầu mào phương nam"], what: Goal::One(&["cassowary"]), coins: 130, place: Some(8),
        why: ["Your ticket is paid. It cannot fly, but it can run. Look at the forest floor, early or late, and keep your distance.", "Vé của bạn đã được trả. Nó không biết bay nhưng chạy được. Hãy nhìn nền rừng, sáng sớm hoặc chiều muộn, và giữ khoảng cách."] },
    Mission { name: ["The new teacher", "Người thầy mới"], goal: ["Find 15 species, then show your photos to the children at the school", "Tìm 15 loài, rồi cho các em ở trường xem ảnh của bạn"], what: Goal::School(2), coins: 100, place: Some(0),
        why: ["People protect what they know by name.", "Người ta bảo vệ những gì họ biết tên."] },
    Mission { name: ["The full field book", "Cuốn sổ đầy"], goal: ["Find all 60 birds and animals", "Tìm đủ 60 loài chim và thú"], what: Goal::Book(60), coins: 300, place: None,
        why: ["The last ones are the hardest. Look at the map: every species has its own home, month and hour.", "Những loài cuối cùng là khó nhất. Hãy xem bản đồ: mỗi loài có nơi ở, tháng và giờ riêng."] },
];
pub fn need(m: usize) -> u32 { match MISSIONS[m].what { Goal::Species(n) | Goal::Trash(n) | Goal::Snare(n) | Goal::In(_, n) | Goal::Dawn(n) | Goal::Book(n) | Goal::Spot(n) | Goal::Manual(n) | Goal::Flight(n) => n, Goal::School(2) => 15, _ => 1 } }

pub struct Page { pub title: [&'static str; 2], pub lines: [[&'static str; 2]; 3], pub pics: &'static [&'static str] }
pub struct Ask { pub q: [&'static str; 2], pub a: [[&'static str; 2]; 3], pub right: usize, pub why: [&'static str; 2] }
pub struct Lesson { pub name: [&'static str; 2], pub pages: &'static [Page], pub asks: &'static [Ask] }
pub static LESSONS: [Lesson; 4] = [
    Lesson { name: ["Lesson 1: Know the birds", "Bài 1: Hiểu về chim"], pages: &[
        Page { title: ["The bill is a tool", "Mỏ là dụng cụ"], pics: &["crimson", "wtk", "shrike"], lines: [
            ["Sunbirds have a long, thin, curved bill. It reaches the nectar deep in a flower.", "Chim hút mật có mỏ dài, mảnh và cong. Mỏ với tới mật nằm sâu trong hoa."],
            ["The kingfisher has a strong, straight bill to catch lizards, crabs and big insects.", "Sả có mỏ thẳng và khỏe để bắt thằn lằn, cua và côn trùng lớn."],
            ["The shrike has a small hook at the tip, like a tiny bird of prey.", "Bách thanh có móc nhỏ ở đầu mỏ, như một loài chim săn mồi tí hon."]] },
        Page { title: ["Every bird has its home", "Mỗi loài có nơi ở riêng"], pics: &["sandp", "laugh", "brt"], lines: [
            ["The home of a bird is called its habitat. It finds food, shelter and a place for the nest there.", "Nơi ở của chim gọi là sinh cảnh. Ở đó nó có thức ăn, chỗ trú và chỗ làm tổ."],
            ["The sandpiper walks at the edge of the water. The laughingthrush lives in the shade of the forest. The rock thrush stands on rocks.", "Choắt nhỏ đi ở mép nước. Khướu mào trắng sống trong bóng rừng. Hoét đá đứng trên đá."],
            ["So first ask: where am I? Then you already know which birds are possible.", "Vì vậy hãy hỏi trước: mình đang ở đâu? Khi đó bạn đã biết có thể gặp loài nào."]] },
        Page { title: ["When to look", "Tìm lúc nào"], pics: &["magpie", "ruby", "loris"], lines: [
            ["Early morning is best: birds sing and are hungry. Late afternoon is good, too.", "Sáng sớm là tốt nhất: chim hót và đang đói. Chiều muộn cũng tốt."],
            ["Some birds are guests. They come from the north in winter and leave in spring.", "Một số loài là khách. Chúng từ phương bắc đến vào mùa đông và rời đi vào mùa xuân."],
            ["A few animals wake up only at night.", "Một vài con vật chỉ thức vào ban đêm."]] },
        Page { title: ["Say the right name", "Gọi đúng tên"], pics: &["drongo", "treepie", "malkoha"], lines: [
            ["Look at size and shape first, then at the colours. These three are all dark with a long tail.", "Nhìn kích thước và hình dáng trước, rồi mới đến màu. Ba loài này đều sẫm màu và có đuôi dài."],
            ["The drongo has two wires with small flags. The tail of the treepie gets wider at the end. The malkoha has a green bill and red skin round the eye.", "Chèo bẻo có hai sợi dài với lá cờ nhỏ. Đuôi chim khách rộng dần ở cuối. Phướn có mỏ xanh và da đỏ quanh mắt."],
            ["What does it do, and where? This often tells you the name.", "Nó đang làm gì, ở đâu? Điều đó thường cho bạn biết tên."]] },
        ], asks: &[
        Ask { q: ["A bird has a long, thin, curved bill. What does it like?", "Một con chim có mỏ dài, mảnh và cong. Nó thích gì?"], a: [["Fish", "Cá"], ["Nectar from flowers", "Mật hoa"], ["Hard seeds", "Hạt cứng"]], right: 1, why: ["The long bill reaches deep into the flower.", "Mỏ dài với sâu vào trong hoa."] },
        Ask { q: ["Where do you look for a Common Sandpiper?", "Bạn tìm Choắt nhỏ ở đâu?"], a: [["At the edge of the water", "Ở mép nước"], ["In the deep forest", "Trong rừng sâu"], ["On a roof in the city", "Trên mái nhà trong phố"]], right: 0, why: ["It walks along beaches, rocks, rivers and wet land.", "Nó đi dọc bãi cát, bờ đá, sông và đất ngập nước."] },
        Ask { q: ["When do most birds sing?", "Phần lớn chim hót khi nào?"], a: [["At noon", "Giữa trưa"], ["At midnight", "Nửa đêm"], ["Early in the morning", "Sáng sớm"]], right: 2, why: ["The air is cool and quiet, and they are hungry.", "Không khí mát và yên, và chúng đang đói."] }] },
    Lesson { name: ["Lesson 2: Be a friend of nature", "Bài 2: Làm bạn với thiên nhiên"], pages: &[
        Page { title: ["The bird comes first", "Con chim là trên hết"], pics: &["magpie", "pond", "bulbul"], lines: [
            ["When a bird stops eating, stands tall and looks at you, you are too close. Stop. Go back a little.", "Khi chim ngừng ăn, đứng thẳng và nhìn bạn, bạn đã đến quá gần. Dừng lại. Lùi một chút."],
            ["Every flight costs strength. A tired guest from the north needs that strength for its long journey.", "Mỗi lần bay lên đều tốn sức. Vị khách mệt mỏi từ phương bắc cần sức cho chuyến đi dài."],
            ["Come slowly, low and quietly. Let the bird decide.", "Hãy đến chậm, thấp và lặng. Để con chim quyết định."]] },
        Page { title: ["Nests are secret", "Tổ chim là bí mật"], pics: &["ornate", "btbe", "wtk"], lines: [
            ["Do not go near a nest and do not cut branches for a better picture. The parents may leave their young.", "Đừng lại gần tổ và đừng cắt cành để ảnh đẹp hơn. Chim bố mẹ có thể bỏ con."],
            ["Do not tell the place of a nest or a rare animal on the internet. Hunters read it, too.", "Đừng nói vị trí tổ hay loài hiếm trên mạng. Kẻ săn bắt cũng đọc được."],
            ["The game does not show the real living places of the doucs for the same reason.", "Vì lý do đó, trò chơi không cho biết nơi sống thật của voọc."]] },
        Page { title: ["No tricks", "Không dùng mẹo"], pics: &["ruby", "loris", "rhesus"], lines: [
            ["Do not play calls again and again to bring a bird closer. It thinks a rival is there and loses time and strength.", "Đừng mở tiếng chim liên tục để dụ chim. Nó tưởng có đối thủ, mất thời gian và sức lực."],
            ["Do not feed wild animals. Monkeys that get food from people become bold and sick.", "Đừng cho thú hoang ăn. Khỉ được người cho ăn sẽ dạn và dễ bệnh."],
            ["No flash and no white light at night. A weak red lamp is kinder.", "Ban đêm không dùng đèn flash hay ánh sáng trắng. Đèn đỏ yếu dịu hơn."]] },
        Page { title: ["Leave it as it was", "Để mọi thứ như cũ"], pics: &["sandp", "laugh", "eagle"], lines: [
            ["Stay on the trail and leave the car on the road. Drive slowly: a fast car frightens birds and can hit animals.", "Đi trên đường mòn và để xe trên đường lớn. Hãy lái chậm: xe chạy nhanh làm chim sợ và có thể đâm vào thú."],
            ["Take your rubbish home, and one more piece that is not yours.", "Mang rác của mình về, và thêm một mẩu không phải của mình."],
            ["Never buy a bird that was caught in the wild. When you see traps or nets, tell the forest rangers.", "Đừng bao giờ mua chim bắt từ tự nhiên. Khi thấy bẫy hoặc lưới, hãy báo kiểm lâm."]] },
        ], asks: &[
        Ask { q: ["The bird stops eating and looks at you. What do you do?", "Con chim ngừng ăn và nhìn bạn. Bạn làm gì?"], a: [["Run to it quickly", "Chạy nhanh tới"], ["Stop and go back a little", "Dừng lại và lùi một chút"], ["Clap my hands so that it flies", "Vỗ tay cho nó bay"]], right: 1, why: ["It is telling you that you are too close.", "Nó đang cho bạn biết bạn đã đến quá gần."] },
        Ask { q: ["You find a nest with young birds. What is right?", "Bạn thấy một tổ có chim non. Điều gì đúng?"], a: [["Go away quietly and tell nobody the place", "Lặng lẽ đi và không nói vị trí"], ["Cut the leaves for a clear photo", "Cắt lá để ảnh rõ hơn"], ["Write the place on the internet", "Đăng vị trí lên mạng"]], right: 0, why: ["The parents come back only when it is quiet.", "Chim bố mẹ chỉ quay lại khi yên tĩnh."] },
        Ask { q: ["You see a net or a wire trap in the forest.", "Bạn thấy lưới hoặc bẫy dây trong rừng."], a: [["Say nothing", "Không nói gì"], ["Take the bird home", "Mang chim về nhà"], ["Note the place and tell the rangers", "Ghi lại vị trí và báo kiểm lâm"]], right: 2, why: ["Rangers know how to help the animal and how to take traps away safely.", "Kiểm lâm biết cách cứu con vật và gỡ bẫy an toàn."] }] },
    Lesson { name: ["You are the teacher today", "Hôm nay bạn là thầy"], pages: &[
        Page { title: ["The children look at your photos", "Các em xem ảnh của bạn"], pics: &["wtk", "douc", "crimson"], lines: [
            ["You show your field book. Nobody talks. Then a girl says: \"This one sings behind my house! Now I know its name.\"", "Bạn mở cuốn sổ. Không ai nói gì. Rồi một em gái kêu lên: \"Con này hót sau nhà em! Giờ em biết tên nó rồi.\""],
            ["A boy asks where he can buy a bird. You tell him: go outside at six in the morning, and be quiet. It costs nothing.", "Một em trai hỏi mua chim ở đâu. Bạn trả lời: sáu giờ sáng hãy ra ngoài và giữ yên lặng. Chẳng mất đồng nào."],
            ["Tomorrow they want to go with you.", "Ngày mai các em muốn đi cùng bạn."]] },
        ], asks: &[] },
    Lesson { name: ["Lesson 3: How a camera works", "Bài 3: Máy ảnh hoạt động thế nào"], pages: &[
        Page { title: ["Shutter: how long the light comes in", "Tốc độ: ánh sáng vào bao lâu"], pics: &["sandp", "btbe"], lines: [
            ["The shutter is a door. It opens for a very short time: 1/500 means one second cut into 500 parts.", "Màn trập là một cánh cửa. Nó mở trong thời gian rất ngắn: 1/500 là một giây chia thành 500 phần."],
            ["A short time freezes movement. For a sitting bird use 1/250 or faster.", "Thời gian ngắn làm đứng yên chuyển động. Với chim đang đậu, dùng 1/250 hoặc nhanh hơn."],
            ["Wings are very fast. For a bird in flight use 1/1600 or faster.", "Cánh chim rất nhanh. Với chim đang bay, dùng 1/1600 hoặc nhanh hơn."]] },
        Page { title: ["Aperture: how big the hole is", "Khẩu độ: lỗ to hay nhỏ"], pics: &["wtk", "rtrogon"], lines: [
            ["The light goes through a hole in the lens. f/5.6 is a big hole, f/16 is a small one. Small number, much light.", "Ánh sáng đi qua một lỗ trong ống kính. f/5.6 là lỗ to, f/16 là lỗ nhỏ. Số nhỏ, nhiều ánh sáng."],
            ["A big hole also makes the background soft, so the bird stands out.", "Lỗ to cũng làm nền mờ đi, nên con chim nổi bật."],
            ["Every lens has a limit. Strong, expensive lenses can open wider.", "Mỗi ống kính có giới hạn. Ống kính mạnh và đắt tiền mở được to hơn."]] },
        Page { title: ["ISO: how sensitive the camera is", "ISO: máy nhạy sáng đến đâu"], pics: &["laugh", "ruby"], lines: [
            ["When there is little light, raise the ISO. The picture gets brighter.", "Khi thiếu sáng, hãy tăng ISO. Ảnh sẽ sáng hơn."],
            ["A very high ISO makes small dots in the picture. A picture with dots is still better than a blurred one.", "ISO rất cao làm ảnh có hạt nhỏ. Ảnh có hạt vẫn tốt hơn ảnh bị nhòe."],
            ["Sun on the beach: about 200. Shade in the forest: often 1600 or more.", "Nắng trên bãi biển: khoảng 200. Bóng râm trong rừng: thường 1600 trở lên."]] },
        Page { title: ["Put it together", "Ghép lại với nhau"], pics: &["eagle", "drongo"], lines: [
            ["First choose the shutter for the bird: sitting or flying. Then open the aperture.", "Trước hết chọn tốc độ theo con chim: đậu hay bay. Rồi mở khẩu độ."],
            ["Now change the ISO until the mark of the light meter stands in the middle.", "Rồi đổi ISO đến khi vạch đo sáng nằm ở giữa."],
            ["In the camera: G = auto or manual. Arrows left and right choose, up and down change.", "Trong máy ảnh: G = tự động hoặc chỉnh tay. Mũi tên trái phải để chọn, lên xuống để đổi."]] },
        ], asks: &[
        Ask { q: ["A bird flies past. Which shutter do you choose?", "Một con chim bay qua. Bạn chọn tốc độ nào?"], a: [["1/60", "1/60"], ["1/250", "1/250"], ["1/2500", "1/2500"]], right: 2, why: ["Only a very short time freezes the wings.", "Chỉ thời gian rất ngắn mới làm đứng yên đôi cánh."] },
        Ask { q: ["Which aperture lets in the most light?", "Khẩu độ nào cho nhiều ánh sáng nhất?"], a: [["f/5.6", "f/5.6"], ["f/11", "f/11"], ["f/16", "f/16"]], right: 0, why: ["Small number, big hole, much light.", "Số nhỏ, lỗ to, nhiều ánh sáng."] },
        Ask { q: ["It is dark in the forest and the picture is too dark. What helps?", "Trong rừng tối và ảnh quá tối. Điều gì giúp được?"], a: [["A lower ISO", "ISO thấp hơn"], ["A higher ISO", "ISO cao hơn"], ["A shorter shutter time", "Thời gian mở ngắn hơn"]], right: 1, why: ["A higher ISO makes the camera more sensitive.", "ISO cao hơn làm máy nhạy sáng hơn."] }] },
];
