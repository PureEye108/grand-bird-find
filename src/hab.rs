//! Habitats: which bird may sit where, and the texts that explain it. This table decides every seat in the game.
use crate::data::SPECIES;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Hab { Forest, Edge, Stream, Sand, Rocks, Wet, River, Park, Sky }
use Hab::*;
pub const HABS: [Hab; 9] = [Forest, Edge, Stream, Sand, Rocks, Wet, River, Park, Sky];

pub struct Info { pub name: [&'static str; 2], pub text: [&'static str; 2], pub col: [f32; 3] }
pub fn info(h: Hab) -> &'static Info { &INFO[h as usize] }
static INFO: [Info; 9] = [
    Info { name: ["Deep forest", "Trong rừng"], col: [0.20, 0.42, 0.22],
        text: ["Tall trees, shade and wet leaves. Many birds here are heard long before they are seen. Look at middle height and in the crowns, and wait.",
               "Cây cao, bóng râm và lá ẩm. Nhiều loài ở đây nghe thấy tiếng rất lâu trước khi nhìn thấy. Hãy nhìn tầng giữa và tán cây, rồi chờ."] },
    Info { name: ["Forest edge", "Bìa rừng"], col: [0.52, 0.74, 0.30],
        text: ["Where the trees meet the open: bushes, flowers, wires and dry branches. Light and insects are here, so many kinds of birds are, too.",
               "Nơi rừng gặp chỗ trống: bụi cây, hoa, dây điện và cành khô. Ở đây có nắng và côn trùng nên cũng có nhiều loài chim."] },
    Info { name: ["Forest stream", "Suối rừng"], col: [0.36, 0.74, 0.86],
        text: ["Clear running water between stones. Birds come for the insects of the water. Look at the wet rocks and the low branches.",
               "Nước trong chảy giữa đá. Chim đến tìm côn trùng sống dưới nước. Hãy nhìn các tảng đá ướt và cành thấp."] },
    Info { name: ["Sandy beach", "Bãi cát"], col: [0.97, 0.87, 0.62],
        text: ["Open sand and small waves. Shore birds walk along the wet line and look for food. There is nowhere to hide, so go low and slowly.",
               "Cát trống và sóng nhỏ. Chim ven bờ đi dọc mép nước tìm mồi. Không có chỗ nấp, nên hãy xuống thấp và đi chậm."] },
    Info { name: ["Rocky shore", "Bờ đá biển"], col: [0.60, 0.58, 0.60],
        text: ["Big stones between forest and sea. A few birds like exactly this: they stand on the highest stone and look around.",
               "Đá lớn giữa rừng và biển. Một số loài chỉ thích nơi này: chúng đứng trên tảng đá cao nhất và nhìn quanh."] },
    Info { name: ["Wetland", "Đất ngập nước"], col: [0.44, 0.60, 0.44],
        text: ["Shallow water, mud and reeds. Fish, crabs and insects live here, and birds with long legs and patience come to catch them.",
               "Nước nông, bùn và lau sậy. Cá, cua và côn trùng sống ở đây; những loài chim chân dài và kiên nhẫn đến bắt chúng."] },
    Info { name: ["River bank", "Bờ sông"], col: [0.62, 0.56, 0.40],
        text: ["Mud, stones and long grass beside slow water. Look at the edge of the water and at the tops of the small bushes.",
               "Bùn, đá và cỏ cao bên dòng nước chậm. Hãy nhìn mép nước và ngọn các bụi nhỏ."] },
    Info { name: ["Park and gardens", "Công viên và vườn"], col: [0.66, 0.82, 0.42],
        text: ["Trees, lawns and flowers between houses. Some birds live well beside people. They sing here early in the morning.",
               "Cây, bãi cỏ và hoa giữa những ngôi nhà. Một số loài sống tốt bên con người. Chúng hót ở đây từ sáng sớm."] },
    Info { name: ["Sky over the coast", "Bầu trời ven biển"], col: [0.62, 0.84, 0.96],
        text: ["Large birds of prey glide here on the wind. Stand in the open and look up.",
               "Chim săn mồi lớn lượn theo gió. Hãy đứng chỗ trống và nhìn lên."] },
];

/// homes of each species, the most typical first. eats, good to know (sources in CREDITS.txt)
pub struct Life { pub id: &'static str, pub home: &'static [Hab], pub eats: [&'static str; 2], pub know: [&'static str; 2] }
pub static LIFE: [Life; 24] = [
    Life { id: "bulbul", home: &[Edge, Park], eats: ["Fruit, nectar and insects", "Quả, mật hoa và côn trùng"], know: ["Outside the nesting season they sleep together, sometimes a hundred or more.", "Ngoài mùa làm tổ, chúng ngủ chung với nhau, có khi cả trăm con trở lên."] },
    Life { id: "magpie", home: &[Park, Edge], eats: ["Mostly insects and other small animals", "Chủ yếu là côn trùng và động vật nhỏ khác"], know: ["Males copy the calls of other birds in their own song. It nests in tree holes and holes in walls.", "Con trống bắt chước tiếng chim khác trong bài hót của mình. Làm tổ trong hốc cây và lỗ tường."] },
    Life { id: "wtk", home: &[Edge, Park, River, Wet], eats: ["Insects, lizards, frogs, crabs and fish", "Côn trùng, thằn lằn, ếch, cua và cá"], know: ["It digs its nest: a tunnel about 50 cm long in a bank of earth.", "Nó tự đào tổ: một đường hầm dài khoảng 50 cm trong bờ đất."] },
    Life { id: "drongo", home: &[Forest, Edge], eats: ["Mostly insects, also fruit and nectar", "Chủ yếu là côn trùng, có cả quả và mật hoa"], know: ["It travels with flocks of other birds, copies their alarm calls, and sometimes steals their food.", "Nó đi cùng đàn chim khác, nhại tiếng báo động của chúng và đôi khi cướp mồi."] },
    Life { id: "crimson", home: &[Edge, Forest], eats: ["Mostly nectar, insects for the young", "Chủ yếu là mật hoa, côn trùng để nuôi con"], know: ["Its nest hangs from a tree. It usually sits down to drink from a flower.", "Tổ của nó treo trên cây. Nó thường đậu xuống để hút mật."] },
    Life { id: "ornate", home: &[Edge, Park], eats: ["Small insects, spiders, nectar and small fruit", "Côn trùng nhỏ, nhện, mật hoa và quả nhỏ"], know: ["The female builds a hanging nest with a side door and uses spider webs.", "Con mái xây tổ treo có cửa bên và dùng cả tơ nhện."] },
    Life { id: "malkoha", home: &[Forest, Edge], eats: ["Mostly insects, also small lizards", "Chủ yếu là côn trùng, có cả thằn lằn nhỏ"], know: ["It is a cuckoo, but it raises its own young.", "Nó thuộc họ cu cu nhưng tự nuôi con."] },
    Life { id: "treepie", home: &[Edge, Park, Forest], eats: ["Insects and fruit", "Côn trùng và quả"], know: ["It lives almost only in trees and uses its long tail for balance.", "Nó hầu như chỉ sống trên cây và dùng đuôi dài để giữ thăng bằng."] },
    Life { id: "laugh", home: &[Forest], eats: ["Insects, spiders, snails, fruit and seeds", "Côn trùng, nhện, ốc, quả và hạt"], know: ["Flocks of 6 to 12. It throws dead leaves aside to find food. Several birds of the group help to feed the young.", "Đàn 6 đến 12 con. Nó hất lá khô để tìm mồi. Nhiều con trong đàn cùng giúp nuôi con non."] },
    Life { id: "shrike", home: &[Edge, Park, River, Wet], eats: ["Mostly insects, sometimes lizards and small birds", "Chủ yếu là côn trùng, đôi khi thằn lằn và chim nhỏ"], know: ["It pushes its prey onto thorns. Many come back to the same winter place every year.", "Nó ghim mồi lên gai nhọn. Nhiều con trở lại đúng nơi trú đông mỗi năm."] },
    Life { id: "gwag", home: &[Stream, River], eats: ["Small animals of the water: flies, beetles, snails", "Động vật nhỏ ở nước: ruồi, bọ cánh cứng, ốc"], know: ["It nests beside fast streams in the north and comes to warmer waters for the winter.", "Nó làm tổ bên suối chảy nhanh ở phương bắc và đến vùng nước ấm hơn vào mùa đông."] },
    Life { id: "brt", home: &[Rocks], eats: ["Insects, small reptiles, berries and seeds", "Côn trùng, bò sát nhỏ, quả mọng và hạt"], know: ["It nests in holes of rocks and walls. The male has a clear, sweet song.", "Nó làm tổ trong hốc đá và tường. Con trống có tiếng hót trong và hay."] },
    Life { id: "ruby", home: &[River, Wet, Stream], eats: ["Insects", "Côn trùng"], know: ["It comes from Siberia for the winter. Only the male has the ruby throat.", "Nó đến từ Siberia để trú đông. Chỉ con trống có họng đỏ như hồng ngọc."] },
    Life { id: "pond", home: &[Wet, River], eats: ["Insects, fish and crabs", "Côn trùng, cá và cua"], know: ["In the nesting season its feathers turn red, blue and white. The rest of the year it is brown and hard to see.", "Vào mùa làm tổ, lông nó thành đỏ, xanh và trắng. Thời gian còn lại nó màu nâu và khó thấy."] },
    Life { id: "sandp", home: &[Sand, Rocks, River, Wet], eats: ["Insects, small crabs and other tiny animals", "Côn trùng, cua nhỏ và các động vật bé khác"], know: ["It flies low over the water with stiff wings and is usually alone.", "Nó bay thấp sát mặt nước với đôi cánh cứng và thường đi một mình."] },
    Life { id: "eagle", home: &[Sky], eats: ["About half is fish; also water birds and turtles", "Khoảng một nửa là cá; có cả chim nước và rùa"], know: ["Pairs may stay together for life. They use tall trees for the nest, often close to water.", "Một cặp có thể sống với nhau suốt đời. Chúng làm tổ trên cây cao, thường gần nước."] },
    Life { id: "btbe", home: &[Sand, River, Wet], eats: ["Flying insects: bees, wasps and dragonflies", "Côn trùng bay: ong, ong bắp cày và chuồn chuồn"], know: ["It hits a bee against the branch before it eats it. Its nest tunnel can be almost 2 metres long.", "Nó đập con ong vào cành trước khi ăn. Hầm tổ của nó có thể dài gần 2 mét."] },
    Life { id: "douc", home: &[Forest], eats: ["Young leaves, buds, fruit, flowers and seeds", "Lá non, chồi, quả, hoa và hạt"], know: ["", ""] },
    Life { id: "rhesus", home: &[Edge], eats: ["", ""], know: ["", ""] },
    Life { id: "squirrel", home: &[Forest, Edge, Park], eats: ["Fruit, seeds, buds and bark", "Quả, hạt, chồi và vỏ cây"], know: ["", ""] },
    Life { id: "dragon", home: &[Stream], eats: ["", ""], know: ["", ""] },
    Life { id: "loris", home: &[Forest], eats: ["", ""], know: ["", ""] },
    Life { id: "rtrogon", home: &[Forest], eats: ["", ""], know: ["", ""] },
    Life { id: "hbf", home: &[Forest, Stream], eats: ["Insects", "Côn trùng"], know: ["", ""] },
];
pub fn life(sp: usize) -> &'static Life { let id = SPECIES[sp].id; LIFE.iter().find(|x| x.id == id).unwrap() }
/// may this species sit in this habitat?
pub fn fits(sp: usize, h: Hab) -> bool { life(sp).home.contains(&h) }
