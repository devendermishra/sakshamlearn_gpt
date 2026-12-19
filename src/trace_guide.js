// Reduce the filled glyph to one connected centre line. Sampling the outline or
// stippling the fill produces two competing routes around Hindi loops.
function compactGlyphMarks(mask, width, height) {
    const seen = new Uint8Array(width * height), marks = [];
    for (let start = 0; start < seen.length; start++) {
        if (seen[start] || mask[start * 4 + 3] <= 100) continue;
        const stack = [start], component = []; seen[start] = 1;
        let x0 = width, x1 = 0, y0 = height, y1 = 0;
        while (stack.length) {
            const i = stack.pop(), x = i % width, y = Math.floor(i / width);
            component.push(i); x0 = Math.min(x0,x); x1 = Math.max(x1,x); y0 = Math.min(y0,y); y1 = Math.max(y1,y);
            for (let dy=-1;dy<=1;dy++) for (let dx=-1;dx<=1;dx++) {
                if (x+dx<0 || x+dx>=width || y+dy<0 || y+dy>=height) continue;
                const next=i+dy*width+dx;
                if (!seen[next] && mask[next*4+3]>100) { seen[next]=1; stack.push(next); }
            }
        }
        const w=x1-x0+1,h=y1-y0+1;
        if (w<=height*.105 && h<=height*.16 && w/h>=.3 && w/h<=3.5 && component.length/(w*h)>.55) {
            // A compact closed letter loop is still a tracing path. Flood the
            // background around this candidate to detect any enclosed counter.
            const stride=w+2, area=new Uint8Array(stride*(h+2)), outside=[0];
            for (const i of component) area[(Math.floor(i/width)-y0+1)*stride+i%width-x0+1]=1;
            area[0]=2;
            while(outside.length) {
                const i=outside.pop(),x=i%stride,y=Math.floor(i/stride);
                for(const [dx,dy] of [[1,0],[-1,0],[0,1],[0,-1]]) {
                    const nx=x+dx,ny=y+dy,next=ny*stride+nx;
                    if(nx>=0&&nx<stride&&ny>=0&&ny<h+2&&!area[next]) {area[next]=2;outside.push(next);}
                }
            }
            if (!area.includes(0)) marks.push({pixels:component, x:(x0+x1)/2,y:(y0+y1)/2,r:Math.max(1,Math.min(height*.03,Math.sqrt(component.length/Math.PI)))});
        }
    }
    return marks;
}

function roundModelDots(ctx) {
    const {width,height}=ctx.canvas;
    const data=ctx.getImageData(0,0,width,height);
    const marks=compactGlyphMarks(data.data,width,height);
    if (!marks.length) return;
    for (const mark of marks) for (const i of mark.pixels) data.data[i*4+3]=0;
    ctx.putImageData(data,0,0);
    ctx.save(); ctx.setTransform(1,0,0,1,0,0);
    for (const {x,y,r} of marks) { ctx.beginPath();ctx.arc(x,y,r,0,Math.PI*2);ctx.fill(); }
    ctx.restore();
}

function traceGuide(mask, width, height, preserveMarks = false) {
    const pixels = new Uint8Array(width * height);
    for (let i = 0; i < pixels.length; i++) pixels[i] = mask[i * 4 + 3] > 100 ? 1 : 0;
    const marks = preserveMarks ? compactGlyphMarks(mask,width,height) : [];
    for (const mark of marks) for (const i of mark.pixels) pixels[i]=0;
    let changed = true;
    while (changed) {
        changed = false;
        for (let pass = 0; pass < 2; pass++) {
            const remove = [];
            for (let y = 1; y < height - 1; y++) {
                for (let x = 1; x < width - 1; x++) {
                    const i = y * width + x;
                    if (!pixels[i]) continue;
                    const p = [pixels[i-width], pixels[i-width+1], pixels[i+1], pixels[i+width+1],
                        pixels[i+width], pixels[i+width-1], pixels[i-1], pixels[i-width-1]];
                    const count = p.reduce((sum, value) => sum + value, 0);
                    const turns = p.reduce((sum, value, j) => sum + (!value && p[(j+1)%8] ? 1 : 0), 0);
                    if (count < 2 || count > 6 || turns !== 1) continue;
                    if (pass === 0 ? p[0]*p[2]*p[4] || p[2]*p[4]*p[6]
                        : p[0]*p[2]*p[6] || p[0]*p[4]*p[6]) continue;
                    remove.push(i);
                }
            }
            for (const i of remove) pixels[i] = 0;
            changed ||= remove.length > 0;
        }
    }
    const neighbors = i => {
        const x = i % width, y = Math.floor(i / width), result = [];
        for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) {
            if ((!dx && !dy) || x+dx < 0 || x+dx >= width || y+dy < 0 || y+dy >= height) continue;
            const next = i + dy * width + dx;
            // A diagonal must not shortcut a corner and introduce tiny false loops.
            if (pixels[next] && !(dx && dy && (pixels[i+dx] || pixels[i+dy*width]))) result.push(next);
        }
        return result;
    };
    const nodes = new Map();
    for (let i = 0; i < pixels.length; i++) if (pixels[i]) nodes.set(i, neighbors(i));
    const used = new Set(), paths = [];
    const edge = (a, b) => a < b ? a + ':' + b : b + ':' + a;
    const follow = (start, next) => {
        const path = [start];
        let previous = start;
        while (!used.has(edge(previous, next))) {
            used.add(edge(previous, next));
            path.push(next);
            const adjacent = nodes.get(next);
            if (adjacent.length !== 2) break;
            const after = adjacent.find(i => i !== previous);
            previous = next;
            next = after;
        }
        paths.push(path.map(i => [i % width, Math.floor(i / width)]));
    };
    for (const [i, adjacent] of nodes) {
        if (!adjacent.length) paths.push([[i % width, Math.floor(i / width)]]);
        if (adjacent.length !== 2) for (const next of adjacent) if (!used.has(edge(i, next))) follow(i, next);
    }
    for (const [i, adjacent] of nodes) for (const next of adjacent) if (!used.has(edge(i, next))) follow(i, next);

    // These are suggested tracing directions, not a font-derived stroke order.
    // Open paths run downwards (horizontal paths left to right); loops clockwise.
    for (const path of paths) {
        const first = path[0], last = path.at(-1);
        const closed = first[0] === last[0] && first[1] === last[1];
        const area = closed ? path.slice(1).reduce((sum, p, i) => sum + path[i][0]*p[1] - p[0]*path[i][1], 0) : 0;
        if (closed ? area < 0 : Math.abs(last[1]-first[1]) > Math.abs(last[0]-first[0])
            ? last[1] < first[1] : last[0] < first[0]) path.reverse();
    }
    if (marks.length) paths.marks = marks.map(({x,y,r})=>[x,y,r]);
    return paths;
}

function paintTraceGuide(ctx, paths, options = {}) {
    // Scale dots to the displayed paper, keeping the same visual size across
    // Hindi, English and digit canvases with different backing resolutions.
    const displayWidth = ctx.canvas.getBoundingClientRect().width || ctx.canvas.width;
    const unit = ctx.canvas.width / displayWidth;
    const spacing = (options.spacing ?? 4.5) * unit, radius = 0.85 * unit;
    const arrows = [];
    ctx.save();
    ctx.fillStyle = '#43534e';
    // Letter dots are solid round marks, not short tracing strokes or arrows.
    for (const [x,y,r] of paths.marks || []) { ctx.beginPath();ctx.arc(x,y,r,0,Math.PI*2);ctx.fill(); }
    const placed = new Set();
    function dot(x, y, dotRadius) {
        const key = Math.round(x * 2) + ':' + Math.round(y * 2);
        if (placed.has(key)) return;
        placed.add(key);
        ctx.beginPath(); ctx.arc(x, y, dotRadius, 0, Math.PI * 2); ctx.fill();
    }
    for (const path of paths) {
        const lengths = [0];
        for (let i = 1; i < path.length; i++) lengths.push(lengths.at(-1) + Math.hypot(path[i][0]-path[i-1][0], path[i][1]-path[i-1][1]));
        const total = lengths.at(-1);
        function point(distance) {
            let i = 1;
            while (i < lengths.length - 1 && lengths[i] < distance) i++;
            if (path.length === 1) return path[0];
            const fraction = (distance-lengths[i-1]) / (lengths[i]-lengths[i-1]);
            return path[i].map((value, axis) => path[i-1][axis] + fraction*(value-path[i-1][axis]));
        }
        const first = path[0], last = path.at(-1);
        const closed = path.length > 2 && first[0] === last[0] && first[1] === last[1];
        // A small loop must still read as a loop, rather than two or three
        // large dots. Keep at least eight samples and shrink dots to leave gaps.
        const steps = Math.max(closed ? 8 : 1, Math.round(total / spacing));
        const dotRadius = closed ? Math.min(radius, total / steps * .28) : radius;
        for (let i = 0; i < (closed ? steps : steps + 1); i++) dot(...point(total*i/steps), dotRadius);
        if (total < (options.minArrowLength ?? 20) * unit) continue;
        const middle = total * .48;
        const from = point(Math.max(0, middle - 3*unit)), to = point(Math.min(total, middle + 3*unit));
        if (Math.hypot(to[0]-from[0], to[1]-from[1]) < 3*unit) continue;
        // Keep arrows apart at joins and on small loops.
        if (arrows.some(p => Math.hypot(p[0]-to[0], p[1]-to[1]) < 18*unit)) continue;
        arrows.push(to);
        ctx.save();
        ctx.translate(...to); ctx.rotate(Math.atan2(to[1]-from[1], to[0]-from[0]));
        ctx.strokeStyle = '#1570a6'; ctx.lineWidth = 1.2*unit;
        ctx.lineCap = ctx.lineJoin = 'round';
        ctx.beginPath(); ctx.moveTo(-6*unit, 0); ctx.lineTo(0, 0);
        ctx.moveTo(-3*unit, -2*unit); ctx.lineTo(0, 0); ctx.lineTo(-3*unit, 2*unit); ctx.stroke();
        ctx.restore();
    }
    ctx.restore();
}

if (typeof module !== 'undefined') module.exports = {traceGuide, paintTraceGuide};
