//! Anni the teacher and Nam the guide: what they say, where they stand, the steps of the first visit,
//! and how well every animal is remembered. No drawing in here.
use crate::data::*;
use crate::hab::{info, life, Hab, HABS};
use crate::land::height;
use crate::place::school_at;
use macroquad::math::*;

pub const ANNI: u8 = 1;
pub const NAM: u8 = 2;
/// the boatman of Hoi An
pub const RAU: u8 = 3;

/// who drives the jeep in each country: name with and without Mr
pub fn driver(k: usize) -> ([&'static str; 2], &'static str) { match k { 3 => (["Mr Ravi", "Chú Ravi"], "Ravi"), 4 => (["Mr Kamau", "Chú Kamau"], "Kamau"), 5 => (["Mr Diego", "Chú Diego"], "Diego"), 6 => (["Mr Callum", "Chú Callum"], "Callum"), 7 => (["Mr Kenji", "Chú Kenji"], "Kenji"), 8 => (["Mr Jack", "Chú Jack"], "Jack"), 10 => (["Mr Juma", "Chú Juma"], "Juma"), _ => (["Mr Nam", "Chú Nam"], "Nam") } }
/// skin and hair of the guide
pub fn face_of(k: usize) -> ([f32; 3], [f32; 3]) { match k { 3 => ([0.64, 0.44, 0.31], [0.12, 0.10, 0.10]), 4 => ([0.42, 0.28, 0.20], [0.10, 0.08, 0.08]), 10 => ([0.38, 0.25, 0.18], [0.09, 0.07, 0.07]), 5 => ([0.78, 0.57, 0.43], [0.20, 0.14, 0.10]), 6 => ([0.97, 0.81, 0.72], [0.72, 0.38, 0.18]), 7 => ([0.93, 0.76, 0.62], [0.30, 0.29, 0.30]), 8 => ([0.90, 0.71, 0.57], [0.66, 0.58, 0.46]), _ => ([0.80, 0.58, 0.42], [0.22, 0.20, 0.20]) } }
/// the forest sentences do not fit everywhere
pub fn wood(k: usize) -> bool { matches!(k, 0 | 2 | 5 | 8) }

/// one spoken text: number, who says it, English and Vietnamese. The voice files have the same number.
pub struct Line { pub id: &'static str, pub who: u8, pub t: [&'static str; 2] }
const fn l(id: &'static str, who: u8, en: &'static str, vi: &'static str) -> Line { Line { id, who, t: [en, vi] } }
pub const LINES: &[Line] = &[
    l("w1", ANNI, "Hello! I am Anni, and I teach people about wild birds. Welcome to the wildlife centre of Son Tra.", "Chào bạn! Mình là Anni, mình dạy về chim hoang dã. Chào mừng bạn đến trung tâm động vật hoang dã Sơn Trà."),
    l("w2", ANNI, "I will show you five small things here. Then we walk into the forest together.", "Mình sẽ cho bạn xem năm thứ nhỏ ở đây. Sau đó chúng ta cùng đi vào rừng."),
    l("m1", ANNI, "This is a small model of the forest. Every bird has its own floor, like in a tall house.", "Đây là mô hình nhỏ của khu rừng. Mỗi loài chim có một tầng riêng, như trong một ngôi nhà cao."),
    l("m2", ANNI, "Some look for food on the ground. Some live in the bushes. Others stay high in the crowns. When you know the floor, you know where to look.", "Có loài tìm mồi dưới đất. Có loài sống trong bụi cây. Loài khác ở cao trên tán lá. Biết tầng của chim là biết phải nhìn ở đâu."),
    l("l1", ANNI, "This is the listening wall. In a forest you hear a bird long before you see it. Listen to each voice, and then we try one without the picture.", "Đây là bức tường lắng nghe. Trong rừng, bạn nghe tiếng chim rất lâu trước khi thấy nó. Hãy nghe từng giọng, rồi chúng ta thử một giọng không có hình."),
    l("l2", ANNI, "Good ears! You will hear this voice again outside.", "Tai bạn tốt lắm! Bạn sẽ gặp lại giọng này ở ngoài kia."),
    l("c1", ANNI, "Look at this cage. It is empty, and it stays empty.", "Hãy nhìn chiếc lồng này. Nó trống, và sẽ luôn trống."),
    l("c2", ANNI, "Many wild songbirds are caught and sold because they sing well. A forest without them becomes silent. We only take photos.", "Nhiều loài chim hót bị bắt và bán vì chúng hót hay. Khu rừng không có chúng sẽ im lặng. Chúng ta chỉ chụp ảnh."),
    l("p1", ANNI, "Here is your camera. Outside, there is a small bird made of wood on a post. Hold the right mouse button, bring it into the middle, and take a photo with the left button.", "Đây là máy ảnh của bạn. Ngoài kia có một con chim gỗ trên cọc. Giữ chuột phải, đưa nó vào giữa, rồi bấm chuột trái để chụp."),
    l("p1t", ANNI, "Here is your camera. Outside, there is a small bird made of wood on a post. Touch the camera button, bring the bird into the middle, and take a photo.", "Đây là máy ảnh của bạn. Ngoài kia có một con chim gỗ trên cọc. Chạm nút máy ảnh, đưa con chim vào giữa, rồi chụp."),
    l("p2", ANNI, "Very good. A living bird will not wait so long. That is why we move slowly.", "Rất tốt. Chim sống sẽ không chờ lâu như vậy. Vì thế chúng ta đi thật chậm."),
    l("r1", ANNI, "And now the best part. People brought these four red-whiskered bulbuls to us. They are strong again. Please open the box.", "Và bây giờ là phần hay nhất. Người ta mang bốn con chào mào này đến đây. Chúng đã khỏe lại. Bạn hãy mở hộp nhé."),
    l("r2", ANNI, "There they go. Back to the trees, where they belong.", "Chúng bay rồi. Về lại với cây rừng, nơi chúng thuộc về."),
    l("f1", ANNI, "Come, we go outside. I walk beside you. First, stand still and listen. When a bird calls, turn and look at the place where the voice comes from.", "Đi nào, chúng ta ra ngoài. Mình đi bên cạnh bạn. Trước hết, đứng yên và lắng nghe. Khi có tiếng chim, hãy quay về phía có tiếng kêu."),
    l("f1b", ANNI, "Yes, from there. Your ears found it before your eyes.", "Đúng rồi, ở phía đó. Tai bạn đã tìm thấy nó trước mắt."),
    l("f1c", ANNI, "This is not easy. Your ears will learn it day by day. Let us go on.", "Việc này không dễ. Tai bạn sẽ quen dần từng ngày. Chúng ta đi tiếp nhé."),
    l("f2", ANNI, "There is a bird in this direction. Follow the sign, and walk, do not run.", "Có một con chim ở hướng này. Hãy đi theo dấu chỉ đường, đi bộ thôi, đừng chạy."),
    l("f3", ANNI, "Now it is near. Walk low, a few steps at a time, and stop often. If it looks at you, wait.", "Bây giờ nó ở gần rồi. Hãy cúi thấp, mỗi lần đi vài bước, và hay dừng lại. Nếu nó nhìn bạn, hãy chờ."),
    l("f3t", ANNI, "When you see it well, take your camera and take a photo. I am quiet now.", "Khi bạn thấy rõ, hãy cầm máy ảnh và chụp. Bây giờ mình im lặng nhé."),
    l("f3b", ANNI, "It flew away. That happens to everybody. We look for another one.", "Nó bay mất rồi. Ai cũng gặp chuyện này. Chúng ta tìm con khác nhé."),
    l("f4", ANNI, "That is a good photo, and you know who it is. A name is the beginning of knowing somebody.", "Ảnh đẹp đấy, và bạn đã biết nó là ai. Biết tên là bước đầu để hiểu một người bạn."),
    l("f5", ANNI, "One last thing, the most important. Stay away from nests. Do not play calls to bring birds near. If an animal stops eating because of you, go back a little.", "Một điều cuối, quan trọng nhất. Hãy tránh xa tổ chim. Đừng bật tiếng chim để gọi chúng lại gần. Nếu con vật ngừng ăn vì bạn, hãy lùi lại một chút."),
    l("f6a", ANNI, "Before I let you go: I know a place with tall trees. Come with me. We walk slowly, and there we speak softly.", "Trước khi chia tay: mình biết một chỗ có cây cao. Đi với mình nhé. Chúng ta đi chậm, và ở đó chỉ nói khẽ thôi."),
    l("f6", ANNI, "Look up, slowly. High in that tree sits a red-shanked douc. Use the binoculars. We stay here and do not go under the tree.", "Hãy nhìn lên, thật chậm. Trên cây cao kia có một con voọc chà vá chân nâu. Hãy dùng ống nhòm. Chúng ta đứng ở đây, không đi vào dưới gốc cây."),
    l("f7", ANNI, "You can go alone now. Press H and I tell you about the animal you look at. At the centre, Mr Nam takes you along in his jeep. Have a good day in the forest!", "Bây giờ bạn có thể đi một mình. Bấm H, mình sẽ kể về con vật bạn đang nhìn. Ở trung tâm, chú Nam có thể chở bạn đi bằng xe jeep. Chúc bạn một ngày vui trong rừng!"),
    l("f7t", ANNI, "You can go alone now. Touch my picture and I tell you about the animal you look at. At the centre, Mr Nam takes you along in his jeep. Have a good day in the forest!", "Bây giờ bạn có thể đi một mình. Chạm vào hình của mình, mình sẽ kể về con vật bạn đang nhìn. Ở trung tâm, chú Nam có thể chở bạn đi bằng xe jeep. Chúc bạn một ngày vui trong rừng!"),
    l("q1", ANNI, "Do you know the name? Try it alone first. If you need help, I give you one clue after the other.", "Bạn có biết tên nó không? Hãy tự thử trước. Nếu cần giúp, mình sẽ cho từng gợi ý một."),
    l("q2", ANNI, "Not this one. It costs nothing. Look again.", "Không phải loài này. Không sao cả. Hãy nhìn lại nhé."),
    l("k1", ANNI, "Before you go, a few old friends. Do you still know their names?", "Trước khi đi, có vài người bạn cũ. Bạn còn nhớ tên chúng không?"),
    l("s1", ANNI, "That was a good visit. The birds are still there tomorrow, and so is the forest, if people take care of it.", "Một chuyến đi tốt. Ngày mai chim vẫn ở đó, và rừng cũng vậy, nếu con người biết giữ gìn."),
    l("n1", NAM, "Hello, I am Nam. Sit down beside me. I drive slowly and tell you about the forest. Press Space when you want to stop, and take photos from your seat.", "Chào bạn, chú là Nam. Ngồi cạnh chú nhé. Chú lái chậm và kể cho bạn nghe về rừng. Khi muốn dừng, hãy bấm phím cách, rồi chụp ảnh ngay từ ghế."),
    l("n1t", NAM, "Hello, I am Nam. Sit down beside me. I drive slowly and tell you about the forest. Touch the stop button when you want to stop, and take photos from your seat.", "Chào bạn, chú là Nam. Ngồi cạnh chú nhé. Chú lái chậm và kể cho bạn nghe về rừng. Khi muốn dừng, hãy chạm nút dừng, rồi chụp ảnh ngay từ ghế."),
    l("n2", NAM, "Many birds are less afraid of a quiet car than of a walking person. So we stay in our seats.", "Nhiều loài chim ít sợ một chiếc xe đứng yên hơn là một người đi bộ. Vì vậy chúng ta ngồi yên trên xe."),
    l("n3", NAM, "In the early morning the birds are hungry, and they sing. At noon it is hot, and the forest is quiet. In the late afternoon they come out again.", "Sáng sớm chim đói và hót nhiều. Buổi trưa trời nóng, rừng yên tĩnh. Chiều muộn chúng lại ra ngoài."),
    l("n4", NAM, "Look at the dead branches, too. They look useless, but many birds hunt from there, and others make their nests in old wood.", "Hãy nhìn cả những cành khô. Trông chúng vô ích, nhưng nhiều loài chim săn mồi từ đó, và loài khác làm tổ trong gỗ mục."),
    l("n5", NAM, "Fruit trees feed the birds, and the birds carry the seeds away. So a forest with birds plants itself.", "Cây có quả nuôi chim, và chim mang hạt đi xa. Vì vậy khu rừng có chim tự trồng lấy mình."),
    l("n6", NAM, "I stop here for a moment. Look around slowly. When you are ready, we drive on.", "Chú dừng ở đây một chút. Hãy nhìn quanh thật chậm. Khi nào bạn sẵn sàng, chúng ta đi tiếp."),
    l("n7", NAM, "Look there. I see somebody.", "Nhìn kìa. Chú thấy một bạn ở đó."),
    l("n8", NAM, "I see nobody now. That is the forest, too. We wait, or we drive on.", "Bây giờ chú không thấy con nào. Rừng là thế đấy. Chúng ta chờ, hoặc đi tiếp."),
    l("b1", RAU, "Welcome on board, I am Rau. My family has lived on this river for a long time. Sit in front and keep the camera ready. Press Space when you want to stop.", "Chào mừng lên thuyền, chú là Rau. Gia đình chú sống trên dòng sông này đã lâu. Ngồi phía trước và chuẩn bị máy ảnh nhé. Khi muốn dừng, hãy bấm phím cách."),
    l("b2", RAU, "From a slow boat you come nearer than on foot. The birds know boats. They do not know people who walk in the mud.", "Từ một chiếc thuyền chậm, bạn đến gần chim hơn là đi bộ. Chim quen với thuyền, không quen với người lội bùn."),
    l("b3", RAU, "Look at the stakes of the fishermen. The kingfisher sits there and looks down. When it falls into the water like a stone, it has seen a fish.", "Hãy nhìn những chiếc cọc của người đánh cá. Bồng chanh ngồi ở đó và nhìn xuống. Khi nó lao xuống nước như hòn đá là nó đã thấy cá."),
    l("b4", RAU, "These palms grow with their feet in the water. Their roots hold the mud, and small fish and crabs hide between them. So the herons come.", "Những cây dừa nước này mọc ngay trong nước. Rễ giữ bùn, cá nhỏ và cua trốn giữa các gốc. Vì vậy cò tìm đến."),
    l("b5", RAU, "Plastic in the river ends in the sea. When I see a bottle, I take it with me. It takes only a moment.", "Nhựa trên sông rồi sẽ ra biển. Khi thấy một cái chai, chú vớt lên. Chỉ mất một chút thôi."),
    l("b6", RAU, "I stop the boat here. Look at the edge of the water, slowly, from left to right.", "Chú dừng thuyền ở đây. Hãy nhìn mép nước, thật chậm, từ trái sang phải."),
    l("b7", RAU, "There, look. We have company.", "Kìa, nhìn xem. Chúng ta có bạn rồi."),
    l("b8", RAU, "Nobody here now. The river gives when it wants to. We wait a little, or we go on.", "Bây giờ chưa có ai. Dòng sông cho khi nào nó muốn. Chúng ta chờ một chút, hoặc đi tiếp."),
    l("b9", RAU, "Home again. Come back at another hour: every hour has its own birds.", "Về đến nhà rồi. Hãy quay lại vào giờ khác: mỗi giờ có những loài chim riêng."),
    l("b10", RAU, "All right. I turn the boat, and we go back to the steps.", "Được. Chú quay thuyền, mình về lại bến."),
    l("b11", RAU, "I bring you to the bank. Go and look around. I wait here with the boat.", "Chú đưa bạn vào bờ. Cứ đi xem xung quanh. Chú chờ ở đây với chiếc thuyền."),
    l("n1_1", NAM, "Hello, I am Nam. Sit down beside me. I drive slowly and tell you about this place and its animals. Tell me when you want to stop, and take photos from your seat.", "Chào bạn, chú là Nam. Ngồi cạnh chú nhé. Chú lái chậm và kể cho bạn nghe về nơi này và các con vật ở đây. Khi muốn dừng, hãy nói với chú, rồi chụp ảnh ngay từ ghế."),
    l("n1_3", NAM, "Hello, I am Ravi. Sit down beside me. I drive slowly and tell you about this place and its animals. Tell me when you want to stop, and take photos from your seat.", "Chào bạn, chú là Ravi. Ngồi cạnh chú nhé. Chú lái chậm và kể cho bạn nghe về nơi này và các con vật ở đây. Khi muốn dừng, hãy nói với chú, rồi chụp ảnh ngay từ ghế."),
    l("n1_4", NAM, "Hello, I am Kamau. Sit down beside me. I drive slowly and tell you about this place and its animals. Tell me when you want to stop, and take photos from your seat.", "Chào bạn, chú là Kamau. Ngồi cạnh chú nhé. Chú lái chậm và kể cho bạn nghe về nơi này và các con vật ở đây. Khi muốn dừng, hãy nói với chú, rồi chụp ảnh ngay từ ghế."),
    l("n1_5", NAM, "Hello, I am Diego. Sit down beside me. I drive slowly and tell you about this place and its animals. Tell me when you want to stop, and take photos from your seat.", "Chào bạn, chú là Diego. Ngồi cạnh chú nhé. Chú lái chậm và kể cho bạn nghe về nơi này và các con vật ở đây. Khi muốn dừng, hãy nói với chú, rồi chụp ảnh ngay từ ghế."),
    l("n1_6", NAM, "Hello, I am Callum. Sit down beside me. I drive slowly and tell you about this place and its animals. Tell me when you want to stop, and take photos from your seat.", "Chào bạn, chú là Callum. Ngồi cạnh chú nhé. Chú lái chậm và kể cho bạn nghe về nơi này và các con vật ở đây. Khi muốn dừng, hãy nói với chú, rồi chụp ảnh ngay từ ghế."),
    l("n1_7", NAM, "Hello, I am Kenji. Sit down beside me. I drive slowly and tell you about this place and its animals. Tell me when you want to stop, and take photos from your seat.", "Chào bạn, chú là Kenji. Ngồi cạnh chú nhé. Chú lái chậm và kể cho bạn nghe về nơi này và các con vật ở đây. Khi muốn dừng, hãy nói với chú, rồi chụp ảnh ngay từ ghế."),
    l("n1_8", NAM, "Hello, I am Jack. Sit down beside me. I drive slowly and tell you about this place and its animals. Tell me when you want to stop, and take photos from your seat.", "Chào bạn, chú là Jack. Ngồi cạnh chú nhé. Chú lái chậm và kể cho bạn nghe về nơi này và các con vật ở đây. Khi muốn dừng, hãy nói với chú, rồi chụp ảnh ngay từ ghế."),
    l("n3g", NAM, "The first hours of the morning and the last hours of the day are the best. Around noon, many animals rest.", "Những giờ đầu buổi sáng và những giờ cuối ngày là tốt nhất. Khoảng giữa trưa, nhiều con vật nghỉ ngơi."),
    l("n1_10", NAM, "Jambo! I am Juma. Sit down beside me. In the Serengeti we stay in the car, because the animals are strong and the land is theirs. I stop for you, and you take photos from your seat.", "Jambo! Chú là Juma. Ngồi cạnh chú nhé. Ở Serengeti chúng ta ngồi trên xe, vì thú rất mạnh và đây là đất của chúng. Chú sẽ dừng xe cho bạn, và bạn chụp ảnh ngay từ ghế."),
    l("sf1", ANNI, "Stop, please. This animal is strong, and we are on foot. We go back to the car and look from there.", "Dừng lại nhé. Con vật này rất mạnh, còn chúng ta đang đi bộ. Mình quay lại xe và ngắm từ đó."),
    l("n4g", NAM, "Look at the edges: where the water meets the land, and where the grass meets the bushes. Many animals like such places.", "Hãy nhìn những đường ranh giới: nơi nước gặp đất, nơi cỏ gặp bụi cây. Nhiều con vật thích những chỗ như vậy."),
    l("n5g", NAM, "Look far away first, and then near. In open land, the animals see you long before you see them.", "Hãy nhìn xa trước, rồi mới nhìn gần. Ở nơi trống trải, con vật thấy bạn từ rất lâu trước khi bạn thấy chúng."),
    l("n8g", NAM, "I see nobody now. That happens. We wait a little, or we drive on.", "Bây giờ chú không thấy con nào. Chuyện đó vẫn hay xảy ra. Chúng ta chờ một chút, hoặc đi tiếp."),
    l("n9", NAM, "Here we are again. Thank you for your quiet company.", "Chúng ta về đến nơi rồi. Cảm ơn bạn đã giữ yên lặng cùng chú."),
];
pub fn line(id: &str) -> Option<&'static Line> { LINES.iter().find(|x| x.id == id) }
/// what is said about an animal: only texts that are checked already
pub fn about(sp: usize, k: usize) -> String {
    let s = &SPECIES[sp];
    let lf = life(sp);
    let know = if s.fact[k].is_empty() { lf.know[k] } else { s.fact[k] };
    let dot = |t: &str| if t.is_empty() || t.ends_with(['.', '!', '?']) { t.to_string() } else { format!("{t}.") };
    format!("{} {} {} {}", dot(s.name[k]), dot(s.look[k]), dot(s.find[k]), dot(know)).trim().to_string()
}
/// every text that needs a voice, for the computer that makes them: number, speaker, language, text
pub fn script() {
    for k in 0..2 {
        let g = ["en", "vi"][k];
        for x in LINES { println!("{}\t{}\t{}\t{}", x.id, ["", "anni", "nam", "rau"][x.who as usize], g, x.t[k]); }
        for i in 0..SPECIES.len() { println!("sp_{}\tanni\t{g}\t{}", SPECIES[i].id, about(i, k)); { println!("sn_{}\tnam\t{g}\t{}", SPECIES[i].id, about(i, k)); } }
        // Rau knows the birds and the places of Hoi An
        for i in 0..SPECIES.len() { if SPECIES[i].month[9].iter().any(|v| *v > 0.0) { println!("sb_{}\trau\t{g}\t{}", SPECIES[i].id, about(i, k)); } }
        for h in HABS { if crate::wild::habs(9).contains(&h) { println!("hb_{}\trau\t{g}\t{}. {}", h as usize, info(h).name[k], info(h).text[k]); } }
        for h in HABS { println!("ha_{}\tanni\t{g}\t{}. {}", h as usize, info(h).name[k], info(h).text[k]); println!("hn_{}\tnam\t{g}\t{}. {}", h as usize, info(h).name[k], info(h).text[k]); }
    }
}

// ------------------------------------------------ the centre
/// middle of the open hall beside the school
pub fn hall() -> Vec3 { school_at() + vec3(12.4, 0.0, -9.5) }
/// things in the hall: forest model, listening wall, cage, camera desk, box of the bulbuls
pub const THING: [Vec3; 5] = [vec3(-1.9, 0.0, 3.4), vec3(3.0, 0.0, 1.0), vec3(-2.4, 0.0, -1.2), vec3(2.0, 0.0, -3.9), vec3(-1.4, 0.0, -5.2)];
/// where the person stands in front of them, and where Anni stands
pub const FRONT: [Vec3; 5] = [vec3(-0.2, 0.0, 3.6), vec3(1.0, 0.0, 1.0), vec3(-0.9, 0.0, -1.0), vec3(1.0, 0.0, -3.0), vec3(-0.1, 0.0, -4.5)];
pub const SIDE: [Vec3; 5] = [vec3(-1.2, 0.0, 1.7), vec3(2.4, 0.0, -1.5), vec3(-2.0, 0.0, -2.9), vec3(0.3, 0.0, -4.6), vec3(-2.9, 0.0, -4.0)];
pub fn on_floor(p: Vec3) -> Vec3 { let h = hall(); vec3(h.x + p.x, h.y + 0.12, h.z + p.z) }
/// the wooden bird on its post
pub fn wooden() -> Vec3 { let h = hall(); let (x, z) = (h.x + 0.6, h.z - 10.6); vec3(x, height(0, x, z) + 1.35, z) }
pub fn entry() -> Vec3 { on_floor(vec3(0.3, 0.0, 5.9)) }

/// steps of the first visit
pub const S_MODEL: u32 = 1;
pub const S_EARS: u32 = 2;
pub const S_CAGE: u32 = 3;
pub const S_CAM: u32 = 4;
pub const S_FREE: u32 = 5;
pub const S_LISTEN: u32 = 6;
pub const S_GO: u32 = 7;
pub const S_NEAR: u32 = 8;
pub const S_CARE: u32 = 9;
pub const S_DOUC: u32 = 10;
pub const S_BYE: u32 = 11;
pub const DONE: u32 = 20;

/// a walking companion
pub struct Friend { pub pos: Vec3, pub yaw: f32, pub walk: f32, pub speed: f32, pub low: f32, pub on: bool }
impl Friend { pub fn new() -> Friend { Friend { pos: Vec3::ZERO, yaw: 0.0, walk: 0.0, speed: 0.0, low: 0.0, on: false } } }

/// what is being said
pub struct Talk { pub who: u8, pub text: String, pub voice: String, pub len: f32 }

/// a ride with Nam
pub struct Tour { pub stops: Vec<Vec3>, pub at: usize, pub halt: bool, pub told: u32, pub wait: f32, /// what you asked for: 1 back to the start, 2 to the bank
    pub ask: u8, pub seen: Vec<usize>, pub habs: Vec<Hab> }

// ------------------------------------------------ remembering
/// 0 never met, 1 seen, 2 known, 3 known well; and the hour (of the program) when it is asked again
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Know { pub n: u8, pub due: f32 }
impl Know {
    /// a name was right: without a mistake it goes up, but only when some time has passed
    pub fn right(&mut self, now: f32) { if self.n < 2 { self.n = 2; self.due = now + 8.0; } else if now >= self.due { self.n = 3; self.due = now + if self.due > 0.0 { 48.0 } else { 8.0 }; } }
    pub fn wrong(&mut self, now: f32) { self.n = self.n.clamp(1, 2).min(if self.n == 3 { 2 } else { 1 }); self.due = now + 2.0; }
}
/// so many kinds must be known before a place opens (and the ticket must be paid)
pub const NEED: [usize; crate::place::NP] = [0, 3, 5, 8, 10, 12, 10, 12, 14, 3, 10];

/// clues of Anni, one after the other: so many names are left, and the part of the coins that is paid
pub const CLUES: [(usize, f32); 5] = [(12, 1.0), (9, 0.9), (7, 0.8), (5, 0.7), (4, 0.6)];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn memory() {
        let mut k = Know { n: 0, due: 0.0 };
        k.right(1.0); assert_eq!(k.n, 2);
        k.right(2.0); assert_eq!(k.n, 2);
        k.right(10.0); assert_eq!(k.n, 3);
        k.wrong(11.0); assert_eq!(k.n, 2);
        k.wrong(12.0); assert_eq!(k.n, 1);
    }
}
