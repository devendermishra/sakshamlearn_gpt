"""Author original practice aligned with the local Class 1 textbook chapters."""
from pathlib import Path
import json
root=Path(__file__).resolve().parents[1]; out=root/'src/content'; out.mkdir(exist_ok=True)
baseline=json.loads((root/'review/class1-baseline.json').read_text(encoding='utf-8'))
def q(prompt,answer,wrong,seed=0):
    opts=[answer]+wrong; assert len(set(opts))==4,(prompt,opts)
    n=seed%4; opts=opts[n:]+opts[:n]
    return dict(prompt=prompt,options=opts,answer=opts.index(answer))
def topic(id,title,group,items,recall):
    return dict(id=id,title=title,grade=1,group=dict(id=group,title={'reading':'Read and understand','lesson':'पढ़ो','word-sounds':'Sounds and words','writing':'लिखने का अभ्यास','book-math':'Textbook practice'}[group],guidance='',separate_page=False),exercises=[dict(id=i,kind=k) for i,k in items],recall=recall,break_every=3,revision=0)
def write(name,value): (out/name).write_text(json.dumps(value,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
# Each row: title, printed first page, four original sentences, four comprehension questions.
en=[
('Two Little Hands',1,['I clap my hands.','My feet tap on the floor.','I see a red ball with my eyes.','I hear a bell with my ears.'],[
 ('What do I clap?','My hands',['My feet','My nose','My ears']),('Where do my feet tap?','On the floor',['In the sky','On a cloud','In a nest']),('What colour is the ball?','Red',['Blue','Green','White']),('What do I hear?','A bell',['A drum','A dog','A car'])]),
('Greetings',15,['I say good morning to my teacher.','My friend waves and says hello.','We say thank you when someone helps us.','At bedtime I say good night.'],[
 ('Who do I greet in the morning?','My teacher',['A monkey','A lion','A fish']),('What does my friend say?','Hello',['Good night','Stop','Go away']),('What can I say after getting help?','Thank you',['Good night','Go away','I am a tree']),('When do I say good night?','At bedtime',['At breakfast','At lunch','At playtime'])]),
('Picture Time',47,['A bird sits on a branch.','A monkey climbs a tree.','A fish swims in the pond.','A snake rests near a rock.'],[
 ('Where does the bird sit?','On a branch',['In a cup','In a bag','Under a bed']),('What does the monkey climb?','A tree',['A plate','A spoon','A leaf']),('Where does the fish swim?','In the pond',['On the road','In the sky','On the roof']),('What is near the snake?','A rock',['A bed','A pencil','A shoe'])]),
('The Cap-seller and the Monkeys',54,['A cap-seller carries caps in a basket.','He rests under a shady tree.','A monkey picks up a blue cap.','The man puts the cap back in his basket.'],[
 ('What does the seller carry?','Caps',['Cups','Kites','Shoes']),('Where does the man rest?','Under a tree',['In a boat','On a bus','Under a table']),('What colour is the cap?','Blue',['Pink','Yellow','Black']),('Where does the man put the cap?','In his basket',['In the pond','On the moon','In a nest'])]),
('A Farm',75,['A cow eats green grass.','A hen walks beside the shed.','A goat eats leaves from a bush.','The farmer gives water to the animals.'],[
 ('What does the cow eat?','Grass',['Stones','Caps','Paper']),('What walks beside the shed?','A hen',['A fish','A whale','A shark']),('What does the goat eat?','Leaves',['Books','Shoes','Chalk']),('Who gives water to the animals?','The farmer',['The moon','A stone','A chair'])]),
('Fun with Pictures',84,['A mango is in the basket.','I wash a carrot with clean water.','The watermelon has black seeds.','A green pea rolls onto the plate.'],[
 ('What is in the basket?','A mango',['A cap','A shoe','A book']),('What do I wash?','A carrot',['A chair','A cap','A pencil']),('What colour are the seeds?','Black',['Purple','Pink','Blue']),('Where does the pea roll?','Onto the plate',['Into a shoe','Under a bus','Into the sky'])]),
('The Food We Eat',98,['Mina brings rice for lunch.','Ali has a roti in his lunch box.','The friends sit together to eat.','They wash their hands before lunch.'],[
 ('What does Mina bring?','Rice',['Grass','Chalk','Sand']),('Who has a roti?','Ali',['Mina','Ravi','Tara']),('What do the friends do together?','Eat',['Fly','Swim','Sleep']),('What do they wash before lunch?','Their hands',['Their books','Their bags','Their shoes'])]),
('The Four Seasons',106,['In summer I drink water often.','Rain falls from dark clouds.','In winter I wear a warm coat.','In spring flowers open in the garden.'],[
 ('What do I drink in summer?','Water',['Sand','Paint','Oil']),('What falls from the clouds?','Rain',['Books','Stones','Rice']),('What do I wear in winter?','A warm coat',['A wet towel','A paper bag','A leaf']),('Where do flowers open?','In the garden',['In a shoe','In a box','Under a bed'])]),
('Anandi’s Rainbow',115,['A rainbow shines after the rain.','Anandi takes her paints to the garden.','She paints a violet flower.','Her cat sits quietly beside her.'],[
 ('What shines after the rain?','A rainbow',['A shoe','A bag','A spoon']),('What does Anandi take?','Her paints',['Her lunch','Her shoes','Her pillow']),('What colour is the flower?','Violet',['Black','White','Brown']),('Who sits beside Anandi?','Her cat',['A lion','A farmer','A monkey'])]),
]
hi=[
('मीना का परिवार',1,['मीना घर में रहती है।','माँ खाना बनाती हैं।','दादी मीना को कहानी सुनाती हैं।','मीना सबके साथ मिलकर खेलती है।'],[
 ('मीना कहाँ रहती है?','घर में',['नदी में','पेड़ पर','आसमान में']),('खाना कौन बनाती हैं?','माँ',['बिल्ली','चिड़िया','मछली']),('दादी क्या सुनाती हैं?','कहानी',['सीटी','घंटी','ढोल']),('मीना किसके साथ खेलती है?','सबके साथ',['केवल पत्थर के साथ','केवल बादल के साथ','केवल चाँद के साथ'])]),
('दादा-दादी',8,['दादा बगीचे में बैठे हैं।','दादी मीठा गीत गाती हैं।','मैं दादा को पानी देता हूँ।','हम साथ बैठकर बातें करते हैं।'],[
 ('दादा कहाँ बैठे हैं?','बगीचे में',['नदी में','पेड़ पर','छत के ऊपर हवा में']),('गीत कौन गाती हैं?','दादी',['बिल्ली','गाय','मछली']),('मैं दादा को क्या देता हूँ?','पानी',['रेत','पत्थर','पत्ते']),('हम साथ बैठकर क्या करते हैं?','बातें',['तैरते हैं','उड़ते हैं','दौड़ते हैं'])]),
('रीना का दिन',11,['रीना सुबह जल्दी उठती है।','वह अपने दाँत साफ करती है।','रीना नाश्ते में पराठा खाती है।','फिर वह बस्ता लेकर स्कूल जाती है।'],[
 ('रीना कब उठती है?','सुबह',['रात को','शाम को','दोपहर में']),('रीना क्या साफ करती है?','दाँत',['बस्ता','जूते','खिड़की']),('रीना नाश्ते में क्या खाती है?','पराठा',['पत्थर','कागज़','मिट्टी']),('रीना कहाँ जाती है?','स्कूल',['नदी','जंगल','खेत'])]),
('रानी भी',16,['रमा ने अपनी कंघी उठाई।','रानी ने भी बाल सँवारे।','दोनों ने अपनी चप्पल पहनी।','फिर दोनों साथ खेलने गईं।'],[
 ('रमा ने क्या उठाया?','कंघी',['गेंद','कटोरी','किताब']),('रानी ने क्या सँवारे?','बाल',['पेड़','खेत','घर']),('दोनों ने क्या पहनी?','चप्पल',['टोपी','माला','घड़ी']),('दोनों क्या करने गईं?','खेलने',['सोने','तैरने','पढ़ाने'])]),
('मिठाई',25,['बंदर पेड़ पर बैठा है।','गिलहरी छोटी मिठाई देखती है।','मित्र मिठाई बाँटकर खाते हैं।','सब एक-दूसरे को धन्यवाद कहते हैं।'],[
 ('पेड़ पर कौन बैठा है?','बंदर',['मछली','बतख','गाय']),('गिलहरी क्या देखती है?','मिठाई',['चप्पल','बस्ता','घड़ी']),('मित्र मिठाई कैसे खाते हैं?','बाँटकर',['छिपाकर','फेंककर','मिट्टी में रखकर']),('सब क्या कहते हैं?','धन्यवाद',['भागो','चुप रहो','दूर जाओ'])]),
('तीन साथी',34,['हाथी जंगल में चलता है।','बकरी पेड़ के पत्ते खाती है।','नदी के पास एक मित्र खड़ा है।','तीनों साथी मिलकर मदद करते हैं।'],[
 ('जंगल में कौन चलता है?','हाथी',['मछली','मुर्गी','बतख']),('बकरी क्या खाती है?','पत्ते',['कागज़','पत्थर','जूते']),('मित्र कहाँ खड़ा है?','नदी के पास',['बिस्तर पर','चाँद पर','बादल में']),('साथी मिलकर क्या करते हैं?','मदद',['झगड़ा','चोरी','शोर ही शोर'])]),
('वाह, मेरे घोड़े!',43,['घोड़ा मैदान में चलता है।','उसके चार पैर हैं।','बच्चा घोड़े को घास देता है।','घोड़ा धीरे-धीरे आगे बढ़ता है।'],[
 ('घोड़ा कहाँ चलता है?','मैदान में',['नदी के अंदर','आसमान में','घर की छत पर']),('घोड़े के कितने पैर हैं?','चार',['दो','तीन','छह']),('बच्चा घोड़े को क्या देता है?','घास',['कागज़','पेंसिल','चॉक']),('घोड़ा किस ओर बढ़ता है?','आगे',['पीछे ही पीछे','ऊपर आकाश में','नीचे मिट्टी में'])]),
('खतरे में साँप',46,['जंगल में जानवर इकट्ठे हुए।','सबने एक-दूसरे की बात सुनी।','साँप के पैर नहीं होते।','बच्चे साँप से दूर रहते हैं।'],[
 ('जानवर कहाँ इकट्ठे हुए?','जंगल में',['रसोई में','स्कूल में','बाज़ार में']),('सबने क्या सुनी?','बात',['घंटी','बाँसुरी','सीटी']),('किसके पैर नहीं होते?','साँप',['गाय','घोड़ा','बकरी']),('बच्चे साँप से कैसे रहते हैं?','दूर',['चिपककर','उसे पकड़कर','उस पर बैठकर'])]),
('आलू की सड़क',54,['भालू ने आलू का बोरा उठाया।','बोरे में एक छोटा छेद था।','रास्ते में आलू गिरते गए।','भालू ने पीछे मुड़कर देखा।'],[
 ('भालू ने किसका बोरा उठाया?','आलू',['किताब','जूते','पत्थर']),('बोरे में क्या था?','छेद',['खिड़की','दरवाज़ा','घड़ी']),('रास्ते में क्या गिरते गए?','आलू',['तारे','जूते','बादल']),('भालू ने किस ओर देखा?','पीछे',['केवल ऊपर','केवल दाएँ','केवल बाएँ'])]),
('झूलम-झूली',60,['बच्चे बगीचे में खेलते हैं।','एक बच्चा झूला झूलता है।','हम अपनी बारी का इंतज़ार करते हैं।','फिर सब मिलकर बीज बोते हैं।'],[
 ('बच्चे कहाँ खेलते हैं?','बगीचे में',['रसोई में','सड़क के बीच','नदी के अंदर']),('बच्चा क्या झूलता है?','झूला',['किताब','कटोरी','बस्ता']),('हम किसका इंतज़ार करते हैं?','अपनी बारी का',['आँधी का','अँधेरे का','झगड़े का']),('सब मिलकर क्या बोते हैं?','बीज',['जूते','कपड़े','किताबें'])]),
('भुट्टे',67,['नाना बाज़ार से भुट्टे लाए।','नीना ने भुट्टे गिने।','नाना ने भुट्टे भूने।','नीना ने सबके साथ भुट्टे खाए।'],[
 ('नाना कहाँ से भुट्टे लाए?','बाज़ार से',['स्कूल से','नदी से','पहाड़ से']),('नीना ने क्या गिने?','भुट्टे',['तारे','पेड़','जूते']),('भुट्टे किसने भूने?','नाना',['बिल्ली','चिड़िया','बकरी']),('नीना ने भुट्टे किसके साथ खाए?','सबके साथ',['केवल बादल के साथ','केवल पेड़ के साथ','केवल चाँद के साथ'])]),
('फूली रोटी',70,['माँ रसोई में रोटी बनाती हैं।','जमाल आटे की लोई देखता है।','गोल रोटी तवे पर पकती है।','सब साथ बैठकर गरम रोटी खाते हैं।'],[
 ('माँ कहाँ रोटी बनाती हैं?','रसोई में',['बगीचे में','कक्षा में','मैदान में']),('जमाल क्या देखता है?','आटे की लोई',['नीली गेंद','लाल टोपी','हरा पत्ता']),('रोटी कहाँ पकती है?','तवे पर',['बस्ते में','पानी में','किताब पर']),('सब क्या खाते हैं?','रोटी',['चॉक','रेत','पत्थर'])]),
('मेला',78,['मेले में रंगीन झंडे लगे हैं।','एक दुकान पर खिलौने हैं।','मीना अपने पिता का हाथ पकड़ती है।','वह एक छोटी गेंद चुनती है।'],[
 ('मेले में कैसे झंडे हैं?','रंगीन',['बिना रंग के','टूटे हुए','गंदे']),('दुकान पर क्या हैं?','खिलौने',['जंगली साँप','बड़े पहाड़','काले बादल']),('मीना किसका हाथ पकड़ती है?','पिता का',['अजनबी का','बंदर का','भालू का']),('मीना क्या चुनती है?','गेंद',['पत्थर','काँटा','लकड़ी का ढेर'])]),
('बरखा और मेघा',85,['बरखा बतख है और मेघा मुर्गी है।','दोनों अपने बच्चों के साथ निकलीं।','रास्ते में एक नदी आई।','बतख पानी में तैर सकती है।'],[
 ('बरखा कौन है?','बतख',['मुर्गी','गाय','बकरी']),('दोनों किसके साथ निकलीं?','बच्चों के साथ',['केवल पत्थरों के साथ','केवल पेड़ों के साथ','केवल बादलों के साथ']),('रास्ते में क्या आई?','नदी',['कक्षा','रसोई','अलमारी']),('बतख क्या कर सकती है?','तैर सकती है',['लिख सकती है','रोटी बना सकती है','बस्ता सी सकती है'])]),
('होली',87,['आज होली का त्योहार है।','मित्र रंगों से खेलते हैं।','हम सबकी सहमति से रंग लगाते हैं।','फिर हम हाथ-मुँह साफ करते हैं।'],[
 ('आज कौन-सा त्योहार है?','होली',['दीवाली','ईद','क्रिसमस']),('मित्र किससे खेलते हैं?','रंगों से',['पत्थरों से','काँच से','काँटों से']),('रंग कब लगाते हैं?','सहमति से',['जबरदस्ती','सोते समय','मना करने पर']),('बाद में हम क्या साफ करते हैं?','हाथ-मुँह',['केवल बस्ता','केवल दरवाज़ा','केवल मेज़'])]),
('जन्मदिवस पर पेड़ लगाओ',91,['आज मेरा जन्मदिन है।','मैंने बगीचे में पौधा लगाया।','मैं पौधे को रोज़ पानी देता हूँ।','बड़ा होकर पेड़ छाया देगा।'],[
 ('आज मेरा क्या है?','जन्मदिन',['पहला स्कूल दिन','खेल दिवस','परीक्षा दिवस']),('मैंने क्या लगाया?','पौधा',['काँटा','काँच','पत्थर']),('पौधे को क्या देता हूँ?','पानी',['तेल','रंग','रेत ही रेत']),('पेड़ क्या देगा?','छाया',['किताब','जूता','बस्ता'])]),
('हवा',94,['हवा से पत्ते हिलते हैं।','पतंग हवा में उड़ती है।','ठंडी हवा अच्छी लगती है।','हम स्वच्छ हवा में साँस लेते हैं।'],[
 ('हवा से क्या हिलते हैं?','पत्ते',['पत्थर के पहाड़','बंद किताब के अक्षर','मिट्टी के नीचे बीज']),('हवा में क्या उड़ती है?','पतंग',['मेज़','कुर्सी','अलमारी']),('कैसी हवा अच्छी लगती है?','ठंडी',['धुएँ वाली','बहुत गर्म','धूल वाली']),('हम स्वच्छ हवा में क्या लेते हैं?','साँस',['खाना','मिठाई','खिलौना'])]),
('कितनी प्यारी है ये दुनिया',98,['मुझे फूल अच्छे लगते हैं।','चिड़िया पेड़ पर गाती है।','मैं नदी को साफ रखता हूँ।','हम सब धरती से प्यार करते हैं।'],[
 ('मुझे क्या अच्छे लगते हैं?','फूल',['काँटे','कूड़ा','धुआँ']),('चिड़िया कहाँ गाती है?','पेड़ पर',['पानी के नीचे','बंद बस्ते में','जूते में']),('मैं किसे साफ रखता हूँ?','नदी',['जूता','कंघी','टोपी']),('हम किससे प्यार करते हैं?','धरती से',['कूड़े से','धुएँ से','गंदगी से'])]),
('चाँद का बच्चा',103,['रात को चाँद निकला है।','आकाश में तारे चमकते हैं।','बच्चा खिड़की से चाँद देखता है।','फिर वह माँ के पास सो जाता है।'],[
 ('चाँद कब निकला है?','रात को',['दोपहर में','नाश्ते के समय','स्कूल की छुट्टी पर']),('आकाश में क्या चमकते हैं?','तारे',['पत्ते','जूते','किताबें']),('बच्चा कहाँ से चाँद देखता है?','खिड़की से',['बंद बस्ते से','किताब के अंदर से','मिट्टी के नीचे से']),('बच्चा किसके पास सो जाता है?','माँ के पास',['जंगल में','सड़क पर','नदी में'])]),
]
coverage=[]; data={'en':[],'hi':[],'math':[],'math-en':[]}
for subject,rows,prefix,group in [('en',en,'aemr','reading'),('hi',hi,'ahsr','lesson')]:
    reading=[]
    if subject=='hi': reading=['अ आ इ ई। उ ऊ ए ऐ। ओ औ।','कमल, कलम, नल, घर।','माला, किताब, पानी, फूल।']
    for index,(title,page,sentences,questions) in enumerate(rows,1):
        tid=f'{subject}1-book-{index:02}'
        checks=[q(prompt,answer,wrong,i) for i,(prompt,answer,wrong) in enumerate(questions)]
        items=[]
        for i,(sentence,check) in enumerate(zip(sentences,checks)):
            items.extend([(f'understand-{i+1}',{'Read':[sentence,check]}),
                          (f'recall-context-{i+1}',{'Choice':q(sentence+'\n'+check['prompt'],questions[i][1],questions[i][2],i+1)}),
                          (f'write-{i+1}',{'Compose':[("Read and copy: " if subject=='en' else 'पढ़ो और लिखो: ')+sentence,1,None]})])
        data[subject].append(topic(tid,title+(' · More practice' if subject=='en' else ' · और अभ्यास'),group,items,checks))
        if subject=='hi': cards=[sentences[0], ' '.join(sentences[1:3]),' '.join(sentences)]
        else:
            words=['hands · feet · eyes · ears','morning · hello · help · night','bird · monkey · fish · snake','cap · basket · tree · man','cow · hen · goat · farmer','mango · carrot · seeds · pea','rice · roti · friends · lunch','summer · rain · winter · spring','rainbow · paints · flower · cat']
            cards=[words[index-1]]+sentences[:3]+[' '.join(sentences[:2]),' '.join(sentences[2:]),' '.join(sentences)]
            if index>6: cards.pop(3)
        reading.extend(cards)
        coverage.append(dict(subject=subject,chapter=index,title=title,pdf=f'books/{"English" if subject=="en" else "Hindi"}/class1/{prefix}1{index:02}.pdf',pdf_pages='all',printed_pages=f'{page}–{rows[index][1]-1}' if index<len(rows) else ('115–122' if subject=='en' else '103–114'),topics=[tid],reading_cards=len(cards),skills='word recognition; sentence comprehension; contextual vocabulary; copying; reading only'))
    assert len(reading)==60,(subject,len(reading))
    # Individual topics allow direct reading access without any mandatory quiz.
    for i,text in enumerate(reading,1):
        data[subject].append(topic(f'{subject}1-read-only-{i:02}',('Reading only' if subject=='en' else 'केवल पढ़ो')+f' · {i:02}',group,[("read",{'ReadOnly':text})],[]))
# Additional recognition and adult-led dictation for existing Hindi forms and English letters.
for subject in ['hi','en']:
    original=next(s['topics'] for s in baseline if s['subject']==subject)
    models=[]
    for t in original:
        for e in t['exercises']:
            if 'Trace' in e['kind']:
                model=e['kind']['Trace']['model']
                if model not in models: models.append(model)
    for ti,t in enumerate(original):
        items=[]
        for e in t['exercises']:
            if 'Trace' not in e['kind']: continue
            model=e['kind']['Trace']['model']; m=models.index(model)
            wrong=[models[(m+j)%len(models)] for j in range(1,4)]
            prompt=(f'Find the same written form: {model}' if subject=='en' else f'पढ़ो और वही रूप चुनो: {model}')
            items.append((e['id']+'-recognise',{'Choice':q(prompt,model,wrong,m)}))
            # The prompt hides the target behind the adult's read-aloud disclosure.
            items.append((e['id']+'-dictation',{'Compose':[("Ask an adult to say the letter or word. Write what you hear." if subject=='en' else 'बड़े अक्षर या शब्द बोलें। सुनकर लिखो।'),1,model]}))
        if items:
            data[subject].append(topic(f'{subject}1-extra-forms-{ti:02}',('Read and remember' if subject=='en' else 'पहचानो और सुनकर लिखो')+' · '+t['title'],'word-sounds' if subject=='en' else 'writing',items,[items[0][1]['Choice']]))
# Mathematics: all 13 chapters, with independent, concrete questions and 4 choices.
math=[
('Finding the Furry Cat!','बिल्ली कहाँ है?',1,[
 ('A cat is below a table. Where is it?','बिल्ली मेज़ के नीचे है। वह कहाँ है?','Under the table','मेज़ के नीचे',['On the table','Inside a bag','Above the tree'],['मेज़ पर','थैले के अंदर','पेड़ के ऊपर']),
 ('A ball is inside a box. Where is it?','गेंद डिब्बे के अंदर है। वह कहाँ है?','Inside','अंदर',['Outside','Above','Behind'],['बाहर','ऊपर','पीछे']),
 ('A bag has 2 books and 5 pencils. Which are more?','थैले में 2 किताबें और 5 पेंसिल हैं। कौन अधिक हैं?','Pencils','पेंसिल',['Books','Both equal','Neither'],['किताबें','दोनों बराबर','कोई नहीं']),
 ('Ria stands between Ali and Mina. Who is in the middle?','रिया अली और मीना के बीच है। बीच में कौन है?','Ria','रिया',['Ali','Mina','Nobody'],['अली','मीना','कोई नहीं'])]),
('What is Long? What is Round?','क्या लंबा है? क्या गोल है?',10,[
 ('Which object can roll in every direction?','कौन-सी वस्तु हर दिशा में लुढ़क सकती है?','A ball','गेंद',['A book','A brick','A box'],['किताब','ईंट','डिब्बा']),
 ('How many sides does a triangle have?','त्रिभुज की कितनी भुजाएँ होती हैं?','3','3',['2','4','5'],['2','4','5']),
 ('Which shape has no corners?','किस आकृति का कोई कोना नहीं होता?','Circle','वृत्त',['Square','Triangle','Rectangle'],['वर्ग','त्रिभुज','आयत']),
 ('How many corners does a square have?','वर्ग के कितने कोने होते हैं?','4','4',['1','2','3'],['1','2','3'])]),
('Mango Treat','आम का स्वाद',18,[]),('Making 10','10 बनाना',33,[]),('How Many?','कितने?',48,[]),('Vegetable Farm','सब्ज़ियों का खेत',64,[]),
('Lina’s Family','लीना का परिवार',72,[
 ('A pencil is 5 blocks long and a spoon is 3 blocks long. Which is longer?','पेंसिल 5 गुटके लंबी और चम्मच 3 गुटके लंबा है। कौन लंबा है?','Pencil','पेंसिल',['Spoon','Both equal','Cannot tell'],['चम्मच','दोनों बराबर','पता नहीं']),
 ('A jug holds 4 cups and a bottle holds 2 cups. Which holds more?','जग में 4 कप और बोतल में 2 कप पानी आता है। किसमें अधिक आता है?','Jug','जग',['Bottle','Both equal','Neither'],['बोतल','दोनों बराबर','कोई नहीं']),
 ('A bag weighs 6 blocks and a toy weighs 2 blocks. Which is heavier?','थैले का भार 6 गुटके और खिलौने का 2 गुटके है। कौन भारी है?','Bag','थैला',['Toy','Both equal','Neither'],['खिलौना','दोनों बराबर','कोई नहीं']),
 ('Which is the shortest: 2, 4, 6 or 8 handspans?','2, 4, 6 और 8 बित्ते में सबसे छोटा कौन है?','2','2',['4','6','8'],['4','6','8'])]),
('Fun with Numbers','संख्याओं के साथ मज़ा',84,[]),
('Utsav','उत्सव',98,[
 ('Red, blue, red, blue, __. What comes next?','लाल, नीला, लाल, नीला, __। आगे क्या आएगा?','Red','लाल',['Blue','Green','Yellow'],['नीला','हरा','पीला']),
 ('2, 4, 6, __. What comes next?','2, 4, 6, __। आगे क्या आएगा?','8','8',['5','7','9'],['5','7','9']),
 ('Circle, square, triangle, circle, square, __.','वृत्त, वर्ग, त्रिभुज, वृत्त, वर्ग, __।','Triangle','त्रिभुज',['Circle','Square','Rectangle'],['वृत्त','वर्ग','आयत']),
 ('Clap, tap, tap, clap, tap, __.','ताली, थपकी, थपकी, ताली, थपकी, __।','Tap','थपकी',['Clap','Jump','Stop'],['ताली','कूदना','रुकना'])]),
('How do I Spend my Day?','मेरा दिन कैसे बीतता है?',105,[
 ('Which meal do we usually eat in the morning?','सुबह सामान्यतः कौन-सा भोजन करते हैं?','Breakfast','नाश्ता',['Lunch','Dinner','Midnight snack'],['दोपहर का भोजन','रात का भोजन','आधी रात का नाश्ता']),
 ('Monday is followed by which day?','सोमवार के बाद कौन-सा दिन आता है?','Tuesday','मंगलवार',['Sunday','Friday','Saturday'],['रविवार','शुक्रवार','शनिवार']),
 ('Which takes longer: blinking or sleeping all night?','पलक झपकने और पूरी रात सोने में किसमें अधिक समय लगता है?','Sleeping all night','पूरी रात सोने में',['Blinking','Both equal','Neither'],['पलक झपकने में','दोनों बराबर','किसी में नहीं']),
 ('What should come before eating food?','भोजन खाने से पहले क्या करना चाहिए?','Wash hands','हाथ धोना',['Wash the plate after eating','Go to sleep','Pack leftovers'],['खाने के बाद थाली धोना','सो जाना','बचा खाना रखना'])]),
('How Many Times?','कितनी बार?',111,[]),('How Much Can We Spend?','हम कितना खर्च कर सकते हैं?',115,[]),
('So Many Toys','इतने सारे खिलौने',120,[
 ('There are 3 dolls and 5 cars. Which group has fewer toys?','3 गुड़िया और 5 गाड़ियाँ हैं। किस समूह में कम खिलौने हैं?','Dolls','गुड़िया',['Cars','Both equal','Neither'],['गाड़ियाँ','दोनों बराबर','कोई नहीं']),
 ('A chart shows 4 red balls and 2 blue balls. How many balls in all?','तालिका में 4 लाल और 2 नीली गेंद हैं। कुल कितनी गेंद हैं?','6','6',['2','4','8'],['2','4','8']),
 ('There are 2 bears, 5 cars and 3 dolls. Which toy is most numerous?','2 भालू, 5 गाड़ियाँ और 3 गुड़िया हैं। सबसे अधिक कौन हैं?','Cars','गाड़ियाँ',['Bears','Dolls','All equal'],['भालू','गुड़िया','सभी बराबर']),
 ('4 children choose mango and 3 choose banana. How many children chose a fruit?','4 बच्चों ने आम और 3 ने केला चुना। कितने बच्चों ने फल चुना?','7','7',['1','4','8'],['1','4','8'])]),
]
for index,(title,htitle,page,checks) in enumerate(math,1):
    for lang in ['math','math-en']:
        english=lang=='math-en'; items=[]; qs=[]
        if checks:
            for j,row in enumerate(checks):
                ep,hp,ea,ha,ew,hw=row; question=q(ep if english else hp,ea if english else ha,ew if english else hw,j)
                qs.append(question); items.append((f'concept-{j+1}',{'Choice':question}))
            # Writing the answer gives a separate response modality, without a visible model.
            for j,question in enumerate(qs):
                items.append((f'write-{j+1}',{'Compose':[("Write your answer: " if english else 'उत्तर लिखो: ')+question['prompt'],1,None]}))
        else:
            for j in range(9 if index==3 else 10 if index==4 else 12):
                if index==3:
                    n=j%9+1; prompt=('Count: ' if english else 'गिनो: ')+'● '*n; answer=n
                elif index==4:
                    a=j%10; prompt=f'{a} + __ = 10'; answer=10-a
                elif index==5:
                    a=j%5+3; b=j%3+1; op='+' if j%2==0 else '−'; answer=a+b if j%2==0 else a-b; prompt=f'{a} {op} {b} = ?'
                elif index==6:
                    a=10+j%7; b=j%4+1; answer=a+b if j%2==0 else a-b; prompt=f'{a} {"+" if j%2==0 else "−"} {b} = ?'
                elif index==8:
                    a=21+j*6; answer=a+1; prompt=(f'What comes after {a}?' if english else f'{a} के बाद क्या आता है?')
                elif index==11:
                    a=j%4+2; b=j%3+2; answer=a*b; prompt=(f'{a} groups of {b} balls. How many balls?' if english else f'{a} समूह में हर समूह में {b} गेंद हैं। कुल कितनी गेंद?')
                else:
                    a=[1,2,5,10][j%4]; b=[2,5,10][j%3]; answer=a+b; prompt=(f'₹{a} and ₹{b}. How many rupees altogether?' if english else f'₹{a} और ₹{b} मिलाकर कितने रुपये?')
                choices=[str(answer+d) for d in [1,2,3]]
                question=q(prompt,str(answer),choices,j); qs.append(question); items.append((f'practice-{j+1:02}',{'Choice':question}))
        # At least ten varied activities per textbook chapter.
        if checks:
            for j in range(2):
                question=qs[j+2]; items.append((f'explain-{j+1}',{'Compose':[("Draw or write how you know: " if english else 'चित्र बनाकर या लिखकर बताओ: ')+question['prompt'],2,None]}))
        data[lang].append(topic(f'math1-book-{index:02}',title if english else htitle,'book-math',items,qs[:4]))
    coverage.append(dict(subject='math',chapter=index,title=title,pdf=f'books/Mathematics/class1/aejm1{index:02}.pdf',pdf_pages='all',printed_pages=f'{page}–{math[index][2]-1}' if index<len(math) else '120–130',topics=[f'math1-book-{index:02}'],skills='concrete concepts; recognition; arithmetic where applicable; written reasoning'))
for subject,topics in data.items(): write(f'class1-{subject}.json',topics)
page_counts={'en':[14,32,7,21,9,14,8,9,8],'hi':[7,3,5,9,9,9,3,8,6,7,3,8,7,2,4,3,4,5,12],'math':[9,8,15,15,16,8,12,14,7,6,4,5,11]}
for subject in ['en','hi','math']:
    n=3 if subject=='hi' else 0
    for c in [c for c in coverage if c['subject']==subject]:
        c['pdf_pages']=[1,page_counts[subject][c['chapter']-1]]
        if subject!='math':
            c['reading_topics']=[f'{subject}1-read-only-{i:02}' for i in range(n+1,n+c['reading_cards']+1)]
            n+=c['reading_cards']
(root/'review/class1-coverage.json').write_text(json.dumps(coverage,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
for subject in ['hi','en','math']:
    before=sum(len(t['exercises']) for t in next(s['topics'] for s in baseline if s['subject']==subject)); added=sum(len(t['exercises']) for t in data[subject]); print(subject,before,added,before+added); assert added>=before
