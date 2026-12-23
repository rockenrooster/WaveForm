/* meta
{"title":"Saturn","family":"space","roles":["main"],"energy":2,"mood":[0.45,0.30],
 "affinity":["saturn","ring","rings"],
 "demo_palette":"gold","cover":"world","disc_art":"emblem","disc_meter":true,"rings":["none"],"disc":[0.0,0.03,0.58],
 "particles":1017856,"clock":[0.20,0.45,1.18],"ring_hold":3.6,"soft_rise":0.16,
 "ring_fx":{"pulse":0.0,"rim":0.0,"shade":0.0,"shock":0.0,"rays":0.0,"dust":0.0},
 "post":{"vignette":0.36,"bloom":0.67,"threshold":0.53,"ca":0.10,"grain":0.47,
         "punch":0.04,"punch_impact":0.12,"flash":0.073,"contrast":1.025}}
*/
// Saturn: the planet itself, turning, and the channel's badge is its face.
//
//   the badge    covers the globe but for a slight border, bulges and leans with it, stands in its light, and goes behind the near rings;
//                where it is dark it is the planet, and the belts run on. Its equalizer plays there (when the song's colours have it play)
//   the notes    strike the ringlets, each its own pitch, bass inside, and run on round them; the same light goes up in the ice over
//                the outer ring, along the field lines to the pole, and through the clouds on the night side as lightning
//   the wave     is the string of ice in the dark gap of the rings, the left channel on the left
//   a build      draws the light in along the field to the pole
//   a drop       sends a wave of sunlight out through the rings
//   the song     is the small moon outside the rings: once round, with a trail of frost
//
// Remastered 2026-12-22 (the owner: "the badge to look like its a part of the surface of the planet, curved/spherical while still being
// able to draw my badge bars", then "the badge should cover the whole planet sphere and be drawn behind the near planet rings", "only allow a
// slight border showing").
//
// The oblate globe, its shadow, its moons and all the ice use the same equatorial frame. +Y is north, +Z is the near side at zero tilt.
// One unit is Saturn's equatorial radius.
const float POLAR = 0.915;
const float PRINT = 0.58;                                   // the disc of the meta: the globe's middle, and how large the badge is there (it bulges)
float scaleOfSystem(){ return u_disc0/PRINT; }
vec2 centerOfSystem(){ return u_disc.xy; }
const float OUTSIDE = 2.683;
const float MOON_TRACK = 2.966;
#define PIX (2.0/u_res.y)
float sq(float x){ return x*x; }
float gauss(float x){ return exp(-x*x); }
float low(float a,float b,float v){ return 1.0-smoothstep(a,b,v); }
float window(float x,float a,float b,float w){
    return smoothstep(a-w,a+w,x)*low(b-w,b+w,x);
}
float line(float x,float w,float px){
    float fw = sqrt(w*w + 0.31*px*px);
    return gauss(x/fw)*w/fw;
}
float maximum(vec3 c){ return max(c.r,max(c.g,c.b)); }
vec3 unitColor(vec3 c){ return c/max(0.015,maximum(c)); }

// In the light, amber haze absorbs blue. In shade, the ice sees the sky.
// The cover's primary gives the penumbra its body and the secondary is
// reflected in the edges of the ice.
struct Light { vec3 night; vec3 gas; vec3 ice; vec3 pearl; vec3 honey; vec3 sun; };
Light lighting(){
    vec3 m=unitColor(C_MID), h=unitColor(C_HI), k=unitColor(C_HOT);
    float blue=smoothstep(0.04,0.47,m.b-min(m.r,m.g));
    float warm=low(0.02,0.26,m.b-m.g)*smoothstep(-0.2,0.18,m.r-m.b);
    float chroma=smoothstep(0.12,0.46,maximum(m)-min(m.r,min(m.g,m.b)));
    vec3 night=mix(unitColor(C_LOW),m,0.23);
    float azure=blue*chroma*smoothstep(0.10,0.34,h.b-h.r);
    vec3 ice=mix(h,vec3(0.034*h.r,1.31*h.g,1.21*h.b),azure);
    vec3 pearl=mix(h,k,0.61);
    vec3 amber=mix(mix(h,k,0.35),k*vec3(1.24,0.44,0.13),chroma);
    amber=mix(amber,coppered(m,0.24),warm);
    vec3 gold=mix(k,unitColor(amber),0.67);
    return Light(night,m,unitColor(ice),pearl,unitColor(amber),gold);
}

float shutter(){ return u_time-u_dt*round(u_time/u_dt); }
float beat(){ return u_kick*u_big; }
float late(){ return smoothstep(0.46,0.82,progress()); }
float energy(){ return smoothstep(0.06,0.98,u_energy); }
float strength(){ return smoothstep(0.42,1.57,u_loud); }
float drawIn(){ return max(u_build,u_impact); }
float release(){ return u_drop*sq(1.0-u_impact); }
float age(){ return u_hits[0].x+shutter(); }

// A new note at the ring, older notes further along the current. Sampling
// level zero keeps a peak in motion as the 60 Hz history scrolls past.
float heard(float pitch,float sec,float blur){
    vec2 n=vec2(textureSize(u_spec,0));
    vec2 p=(vec2(pitch*(n.x-1.0),60.0*(sec-shutter()))+0.5)/n;
    vec2 a=vec2(1.43,0.69)*blur/n, b=vec2(-0.69,1.43)*blur/n;
    return 0.32*specTex(p,0.0)+0.17*(specTex(p+a,0.0)+specTex(p-a,0.0)
                      +specTex(p+b,0.0)+specTex(p-b,0.0));
}
float voiceAt(float pitch,float sec){
    float a=heard(pitch,sec,0.92+0.58*u_soft);
    return sq(sat((a-0.25)/0.68));
}
float waveAt(float r){
    float t=age(), d=r-1.04;
    float q=(d-1.29*t+0.13*t*t)/(0.072+0.041*max(0.0,d));
    return gauss(q)*low(1.72,2.02,t);
}

struct View {
    float r; float s; float c; float axis; mat2 roll;
    vec3 eye; vec3 lamp;
};
View camera(){
    float pr=progress(), t=u_clock, v=u_seed;
    float sweep=sin(pr*PI);
    float node=0.032*t+1.7*v;
    float tilt=0.176+0.126*sq(sin(pr*PI*1.32+0.30))+0.042*sin(node);
    float spin=0.294-0.073*sin(0.039*t+2.1*v)+0.036*sin(pr*TAU);
    float r=0.507+0.028*sweep+0.018*sin(0.071*t+v*5.1);
    float lift=length(vec2(sin(spin),tilt*cos(spin)));
    r*=1.0-0.050*smoothstep(0.418,0.501,lift);
    float c=sqrt(1.0-tilt*tilt);
    vec3 eye=vec3(0.0,tilt,c);
    vec3 sun=normalize(vec3(-0.795,0.415+0.072*cos(pr*TAU),-0.52+0.32*sin(0.031*t+0.35)));
    return View(r*scaleOfSystem(),tilt,c,sqrt(sq(tilt)+sq(POLAR*c)),rot(spin),eye,sun);
}
vec2 viewOf(vec3 p,View v){ return vec2(p.x,p.y*v.c-p.z*v.s); }
vec2 screen(vec3 p,View v){ return centerOfSystem()+v.r*(viewOf(p,v)*v.roll); }
float limb(vec2 q,View v){ return length(q/vec2(1.0,v.axis))-1.0; }
vec3 surface(vec2 q,View v){
    float f=q.x*q.x+sq(q.y/v.axis);
    float z=POLAR/v.axis*sqrt(max(0.0,1.0-f))-(1.0-POLAR*POLAR)*v.s*v.c*q.y/sq(v.axis);
    return vec3(q.x,q.y*v.c+v.s*z,v.c*z-v.s*q.y);
}
// Distance from a ray of sunlight to the oblate globe, in unit-sphere
// coordinates. The outer rings see a wider penumbra.
float sunshine(vec3 p,View v){
    vec3 ell=vec3(1.0,1.0/POLAR,1.0);
    vec3 pt=p*ell, l=normalize(v.lamp*ell);
    float z=min(0.0,dot(pt,l));
    float aa=0.012-0.024*z;
    return smoothstep(1.0-aa,1.0+aa,length(pt-z*l));
}

// The badge on the globe: over all of the side that faces us, but for a slight border of the planet round it, and behind the near rings. It is
// laid on as a map is laid on a ball. How far a point is from the badge's middle is the angle between them, so it bulges toward us and
// closes up toward its edge, which runs along the limb; and a level line in it is a line of latitude, so its wordmark bends as the belts and
// the rings do. x east and y north in its own space (its radius is 1), z how far from its middle. It sways a little as the globe rocks.
const float SEAL = 1.22;                                    // its half width on the globe, radians: 94 % of the disc
vec3 sealed(vec3 at,View v){
    float mid=atan(v.s,POLAR*v.c), sway=0.045*sin(0.061*u_clock+2.0*u_seed);
    vec3 s=normalize(vec3(at.x,at.y/POLAR,at.z)), up=vec3(sin(sway)*cos(mid),sin(mid),cos(sway)*cos(mid));
    float r=atan(length(cross(s,up)),dot(s,up))/SEAL, y=(asin(clamp(s.y,-1.0,1.0))-mid)/SEAL;
    float east=s.x*cos(sway)-s.z*sin(sway);
    return vec3(sign(east)*sqrt(max(0.0,r*r-y*y)),y,r);
}

float icePitch(float r){
    // Give the faint inner ring and the Cassini Division less of the scale.
    return sat(0.068+0.404*(r-1.32)+0.148*smoothstep(1.63,2.055,r)
                    +0.213*smoothstep(2.22,2.61,r));
}
float orbitRate(float r){ return 0.289/(r*sqrt(r)); }

// Longitudinal coordinates of ice carried by the field over the F ring.
// Heights sample the mass of the last few notes. Light can move faster.
float bendAt(float pitch,float trail){
    float s=0.18*heard(pitch,trail+0.034,2.16)+0.32*heard(pitch,trail+0.082,2.67)
           +0.29*heard(pitch,trail+0.139,2.87)+0.16*heard(pitch,trail+0.193,3.24)
           +0.05*heard(pitch,trail+0.246,3.5);
    return sq(sat((s-0.18)/0.71));
}
float highPoint(float phi,float drift){
    float t=u_clock;
    return 0.53+0.24*sin(phi*5.0+0.43*t+2.27*u_seed+drift)
         +0.13*cos(phi*11.0-0.19*t+drift*2.0)+0.094*cos(phi*3.0-0.27*t+0.51);
}

// Two satellites on opposite sides of the equator, and a tiny shepherd
// just outside the rings. Its frosty wake marks one turn per recording.
float trackTilt(View v){ return clamp(v.s+0.135,0.381,0.441); }
struct Satellite { vec3 x; float radius; float pitch; };
Satellite satellite(int id,View v){
    if(id==0){
        float a=PI-TAU*progress();
        float s=trackTilt(v);
        float bend=asin(s)-asin(v.s);
        return Satellite(MOON_TRACK*vec3(cos(a),-sin(bend)*sin(a),cos(bend)*sin(a)),0.051,0.57);
    }
    float nearMoon=id==1?1.0:0.0;
    float offset=(u_seed-0.5)*0.16;
    float a=mix(-1.948-0.00317*u_clock,1.283-0.00232*u_clock,nearMoon)+offset;
    float bend=mix(0.267,0.229,nearMoon);
    float r=mix(3.845,4.146,nearMoon);
    vec3 pos=r*vec3(cos(a),-sin(a)*sin(bend),sin(a)*cos(bend));
    return Satellite(pos,mix(0.088,0.162,nearMoon),mix(0.79,0.23,nearMoon));
}
// Polar precipitation. Heat under the oval and the light over it share
// a magnetic latitude, including the six bends of the northern jet.
float oval(float a){
    return 0.421+0.029*cos(6.0*a-0.13*u_clock)
         +0.032*sin(2.0*a+0.19*u_clock+u_seed*TAU)
         +0.012*cos(9.0*a+0.27*u_clock);
}
float chord(float a){ return 0.475+0.273*cos(a)+0.029*sin(3.0*a+0.08*u_clock); }
float polarPower(){
    return (0.79+0.31*strength()+0.21*release()-0.23*drawIn())*(0.89+0.11*late());
}


float firstLight(){
    float pulse=gauss(max(age(),0.0)/0.205);
    return (0.36+0.30*strength()+0.21*release()+0.43*late()*release()
          +0.42*beat()+0.28*voiceAt(0.438,0.0)+0.28*u_hit+2.03*pulse)
          *(1.0-0.54*drawIn()*(1.0-pulse));
}

#ifndef WF_VERTEX


// Smooth ray footprints at picker size, but no blinking of subpixel stars.
vec3 starGroup(vec2 p,float n,float scale,Light L){
    vec2 co=p*n;
    vec3 h=hash23(floor(co));
    float mag=sq(sq(h.z));
    vec2 d=(fract(co)-0.16-0.68*h.xy)/n;
    float r=(0.00046+0.00135*sq(mag))*scale;
    float w=sqrt(r*r+0.34*sq(PIX));
    float k=exp(-dot(d,d)/(w*w))*sq(r/w);
    float glint=0.66+0.34*sin(1.25*u_time+h.x*382.1);
    vec3 col=mix(L.ice,L.sun,sq(h.y));
    if(mag>0.945){
        float a=length(d);
        k+=0.09*gauss(a/(r*4.0))+0.009*gauss(a/(r*11.0));
        k+=0.059*(line(d.x,0.00073,PIX)+line(d.y,0.00062,PIX))*gauss(a/(0.014*scale));
    }
    return mix(col,vec3(1.0),0.30)*k*sq(mag)*(0.77+2.51*sq(mag))*glint;
}

// Filamentary dust at two distances. The same swathe masks and reveals
// the fainter stars. No star ever moves with a cloud in front of it.
vec2 nebula(vec3 j){
    float swell=fbm3(j*0.71+2.5);
    float w=fbm3(j*2.13+1.4*swell-2.44);
    vec3 warped=j+1.6*vec3(swell,w,0.33*swell+0.67*w);
    float v=0.0,fil=0.0;
    float a=0.39;
    for (int i=0;i<6;i++){
        float n=tnoise(warped);
        v+=a*n;
        fil+=a*(1.0-abs(2.0*n-1.0));
        warped=warped*2.09+1.27*n+vec3(3.43,7.39,11.11);
        a*=0.66;
    }
    float plane=gauss((v-0.55+0.21*(swell-0.5))/0.12);
    float rim=gauss((w+v*0.35-0.74)/0.09);
    float depth=0.06+1.19*smoothstep(0.42,0.74,v);
    return vec2(plane*rim*sq(fil)*(0.37+1.4*sq(w)),depth);
}

vec3 heavens(vec2 p,View v,Light L){
    float t=u_clock, power=energy(), unfold=release();
    float fade=0.63+0.29*power+0.57*unfold-0.17*drawIn();
    vec2 drift=vec2(0.068*cos(t*0.039),0.047*sin(t*0.056));
    vec2 chart=rot(0.031*sin(t*0.044))*(p-drift);
    // Project the inner part of the cover against the limb. Fade to the
    // wider framing before the frame edges, leaving the stars uninterrupted.
    vec2 local=p-centerOfSystem();
    float rad=length(local);
    float along=smoothstep(0.82*v.r,1.34,rad);
    chart=mix(local,chart,along);
    vec2 artP=chart/(2.0*vec2(u_res.x/u_res.y,1.0)*mix(1.088,1.026,along));
    float border=low(0.391,0.50,max(abs(artP.x),abs(artP.y)));
    float r=length(p-centerOfSystem());
    float near=low(0.48,0.92,r);
    vec3 sky=art_soft(0.5+artP,0.52+1.83*near);
    float white=smoothstep(0.10,0.41,art_mean());
    vec3 image=art_cap(sky*art_gain(0.012),mix(0.057,0.016,white));
    vec3 color=image*border*(1.0-0.73*near)*fade;
    color=mix(color,mix(L.night,L.ice,0.52)*luma(color),0.088);
    vec2 m=rot(-0.50)*(p+drift*1.47)+vec2(0.23,0.0);
    vec3 mist=vec3(m*vec2(1.8,3.6),12.1*u_seed+0.008*t);
    float wisps=fbm3(mist+0.88*fbm3(mist*0.83+5.0));
    float seam=fbm3(mist*2.47+1.63*wisps)-0.5;
    float bank=gauss((m.y-0.18-0.74*(wisps-0.5))/0.43);
    float gas=bank*sq(sat((wisps+0.33*seam-0.25)*2.20));
    float lanes=gauss((wisps+0.22*seam-0.61)/0.073);
    float veil=0.0023+0.022*gas*(0.15+lanes);
    color+=C_BG*0.38+L.night*veil*fade+L.ice*(0.026*gas*sq(wisps))*fade;
    vec2 starsAt=rot(0.08*u_seed+0.016*sin(t*0.04))*p+0.21*drift+u_seed*37.0;
    color+=0.61*starGroup(starsAt,6.7,1.19,L)+0.31*starGroup(starsAt+19.2,17.0,0.70,L);
    color+=(0.13+0.76*bank)*starGroup(starsAt+9.7,43.0,0.47,L);
    float distance=length(p*vec2(0.83,1.0));
    float outer=smoothstep(0.54,1.10,distance);
    // A trail of dust crosses the view on the opposite diagonal.
    vec2 stream=rot(-0.615)*(p+drift*1.34);
    float mistMask=outer*gauss(stream.y/0.55);
    if(mistMask>0.002){
        vec2 smoke=nebula(vec3(stream*vec2(1.72,3.14),19.2*u_seed+0.018*t));
        float depth=mistMask*smoke.y;
        vec3 gleam=mix(L.gas,L.ice,smoothstep(-1.01,1.42,p.x+2.14*(seam-0.1)));
        float surf=smoke.x*mistMask;
        color*=exp(-0.84*depth);
        color+=(L.night*(0.009*depth+0.019*surf)+gleam*(0.169*surf*surf+0.018*surf))*fade;
        color+=0.92*starGroup(starsAt*rot(0.41)+4.66,61.0,0.51,L)*surf;
    }
    return color;
}

// A radial section through the ice. The thin C ring lets the clouds through.
// Shadows and reflected light use the same gaps as the visible rings.
float iceDepth(float r,float w){
    float cr=0.25*window(r,1.156,1.494,0.008+w);
    cr*=1.0-0.72*window(r,1.372,1.391,0.002+w);
    float br=0.94*window(r,1.504,2.089,w+0.003);
    br*=1.0-0.37*window(r,1.675,1.777,0.027+w);
    float ar=0.73*window(r,2.214,2.572,w+0.003);
    ar*=1.0-0.89*window(r,2.427,2.461,w+0.002);
    ar*=1.0-0.76*window(r,2.529,2.541,w+0.001);
    float fine=0.30*line(r-2.156,0.008,w)+0.20*line(r-2.181,0.0025,w)
              +0.39*line(r-OUTSIDE,0.0045,w)+0.13*line(r-2.624,0.002,w);
    return cr+br+ar+fine;
}

float ringShadow(vec3 x,View v){
    float d=max(0.0,-x.y/v.lamp.y);
    float radius=length(x.xz+v.lamp.xz*d);
    return 1.0-0.87*sat(iceDepth(radius,0.005+0.024*d)*1.21);
}


// Belts follow latitude, not screen Y. Vortices turn the laminae inside
// them, leaving both ends of the storm attached to the neighbouring jet.
vec2 eddy(vec2 p,vec2 center,vec2 radii,float spin){
    vec2 d=(p-center)/radii;
    return center+radii*(rot(spin*exp(-dot(d,d)))*d);
}
float filament(float x,float f,float w,float phase){
    return (tnoise(vec3(f*x,phase,3.41))-0.5)*low(0.39,1.44,w*f);
}
vec3 currents(vec3 at){
    vec3 i=floor(at), f=fract(at);
    return textureLod(u_noise,(i+f*f*(3.0-2.0*f)+0.5)/64.0,0.0).rgb-0.5;
}
// Follow a material parcel back through a stack of rolling eddies. Each
// one stirs only a fraction of the previous one's span, including at 4K.
vec3 turbulence(vec3 pos,float t,float w){
    vec3 winds=vec3(0.0);
    float gain=0.56, size=7.0;
    for(int i=0;i<6;i++){
        float a=float(i);
        vec3 p=pos*size+vec3(5.63*a,6.75*a+0.017*t,2.19*a);
        vec3 v=currents(p);
        vec3 d=currents(p+0.61*v.zxy+vec3(11.0,7.6,5.5));
        vec3 curl=cross(v,d)+0.44*v;
        float aa=low(0.39,2.0,w*size);
        winds+=gain*aa*curl;
        pos+=0.81*aa*curl/size;
        gain*=0.70;
        size*=2.13;
    }
    return winds;
}
// Light moves east on the night side. A note strikes the cloud tops at
// one latitude and leaves its trace along the same sheared ribbon.
vec3 nightStorms(float lat,float lon,float nl,vec3 wind,float body,Light L){
    float east=smoothstep(-0.17,1.12,lon);
    float region=window(lat,0.035,0.992,0.111)*window(lon,-0.24,1.63,0.20);
    if(region<=0.0) return vec3(0.0);
    float f=sat(0.253+0.522*lat);
    float time=east*0.55;
    // The west limb of the storm stays in contact with the new attacks.
    float live=heard(f,time,0.97);
    float echo=heard(f,time+0.094,1.54);
    float impulse=sat(3.31*(live-echo));
    float light=sq(sat((live-0.48)/0.46));
    float ridge=0.45+0.55*sin(lat*122.0+3.7*wind.z);
    float cell=sat(0.42+1.22*wind.x+0.33*ridge+0.26*body);
    float seam=smoothstep(0.03,0.58,wind.y*2.17+0.14*ridge);
    float spark=(0.21+0.79*cell)*sq(0.17+0.83*seam)*sq(impulse);
    float reach=0.55+0.45*sin(PI*east);
    float fade=region*reach*low(-0.33,0.19,nl)*(0.73+0.27*strength());
    vec3 rays=mix(L.gas,L.ice,sat(0.18+0.73*cell+0.31*wind.z));
    vec3 c=rays*light*(0.018+0.096*sq(cell)+0.19*spark);
    c+=mix(L.honey,L.pearl,0.46)*spark*(0.12+0.24*light);
    return c*fade;
}

vec3 clouds(vec3 surfaceP,vec3 n,View v,Light L){
    float t=u_clock;
    float y=surfaceP.y/POLAR;
    float lat=asin(clamp(y,-1.0,1.0));
    float lon=atan(surfaceP.x,surfaceP.z+1e-7);
    float seed=24.7*u_seed;
    float tail=0.087*t+seed;
    // Curl a westerly wind around the polar hexagon.
    float cap=smoothstep(0.88,0.96,abs(y));
    float hex=cos(6.0*lon-0.13*t);
    lat+=cap*(0.016*hex-0.0022*cos(12.0*lon-0.26*t))*low(0.97,1.0,abs(y));
    vec3 seal=sealed(surfaceP,v);
    float held=u_sprite_k>0.0?1.0:0.0;
    float w=PIX/v.r/(0.38+0.69*max(0.0,dot(v.eye,n)));
    float belt=0.54*sin(lat*19.5+1.8)+0.26*sin(lat*41.3+0.4)+0.20*sin(lat*85.1);
    float z=lon-tail+0.093*belt+0.034*sin(7.1*lat+t*0.21);
    vec3 orbit=vec3(cos(z),sin(z),lat);
    float speed=0.095*t;
    float weather=fbm3(orbit*vec3(5.1,5.1,26.0)+vec3(0,0,speed*0.28));
    float whorls=tnoise(orbit*vec3(16.0,16.0,71.0)+2.7*weather);
    vec3 wind=turbulence(orbit*vec3(1,1,2.18)+0.045*weather,t,w);
    float steam=sat(0.51+1.81*wind.y+0.83*wind.x);
    float drift=0.023*(weather-0.5)+0.009*(whorls-0.5)
                +(0.031+0.039*steam)*wind.z+0.012*wind.y;
    vec2 u=vec2(lon,lat+drift);
    // A long, pale storm train just north of the equator.
    for(int j=0;j<4;j++){
        float k=float(j);
        float a=lon-0.063*t+3.8*u_seed+0.84*k;
        float shift=0.175+0.12*cos(k*2.71+1.8*u_seed);
        float size=0.056+0.025*sin(k*1.64+seed);
        vec2 d=vec2(atan(sin(a),cos(a)),u.y);
        u.y=eddy(d,vec2(0.0,shift),vec2(3.1*size,size),2.93+0.45*sin(0.19*t+k)).y;
    }
    // Narrow secondary vortices ride the boundary between opposing jets.
    float rolled=0.0;
    for(int i=0;i<3;i++){
        float k=float(i);
        float freq=10.0+3.0*k;
        float center=0.48+0.153*k+0.03*sin(seed+3.71*k);
        float ph=(lon-0.052*t)*freq+2.12*k+seed;
        float dx=atan(sin(ph),cos(ph))/freq;
        float width=0.029+0.009*cos(lon-0.052*t+k);
        vec2 d=vec2(dx,u.y-center);
        vec2 q=eddy(d,vec2(0.0),vec2(width*3.01,width),3.1+0.52*sin(0.24*t+2.3*k));
        rolled+=0.13*gauss(length((d+wind.xy*0.042)/vec2(0.053,0.021)));
        u.y+=q.y-d.y;
    }
    float a=u.y;
    float thread=filament(a,80.0,w,23.0)+0.61*filament(a,164.0,w,9.1)+0.42*filament(a,309.0,w,4.3);
    float g=0.46+0.108*cos(20.5*a-0.48)+0.061*sin(42.2*a+0.9)+0.056*cos(86.5*a+4.02);
    g+=0.34*filament(a,31.0,w,16.8)+0.204*thread+0.21*(weather-0.5);
    g+=0.21*wind.x+0.23*wind.y+0.38*rolled;
    g+=0.26*gauss(a/0.145)-0.29*smoothstep(0.40,1.40,abs(a));
    g+=0.265*gauss((a-0.315)/0.021)+0.18*gauss((a+0.45)/0.042);
    g+=0.12*gauss((a-0.566)/0.013)+0.19*gauss((a-0.778)/0.009);
    g+=0.14*gauss((a-1.135)/0.037)+0.34*gauss((a-1.34)/0.031);
    float curd=fbm3(orbit*vec3(52.0,52.0,171.0)+4.8*weather+1.16*whorls);
    g=sat(g+(curd-0.5)*(0.18+0.18*sq(belt)));
    vec3 air=mix(mix(L.gas,L.ice,0.25*steam),L.honey,smoothstep(0.08,0.80,g));
    vec3 color=mix(air,L.sun,0.53*smoothstep(0.51,0.96,g));
    float mu=dot(n,v.eye), nl=dot(n,v.lamp);
    float sun=ringShadow(surfaceP,v);
    // A high layer catches orange grazing light behind the terminator.
    float dawn=nl+0.027*(g-0.48)+0.019*wind.x;
    float day=pow(0.078*log(1.0+exp(12.0*dawn)),0.79)*sun;
    float haze=pow(sat(1.0-mu),2.3);
    float dim=low(-0.48,0.15,nl);
    float bounce=gauss((abs(lat)-0.42)/0.42)*(0.45+0.55*sunshine(vec3(surfaceP.x*1.8,0.0,surfaceP.z*1.8),v));
    float rimFill=pow(sat(-dot(n,normalize(vec3(-1.0,-0.15,-0.15)))),3.0);
    float echo=0.44*voiceAt(0.08,0.07)+0.56*voiceAt(0.31,0.12);
    float refl=(0.72+0.65*echo+0.37*beat()+0.43*release())*bounce;
    vec3 night=L.night*0.007+L.gas*(0.006+0.018*refl)+L.ice*(0.039*rimFill+0.006*refl);
    vec3 c=night*(0.32+1.30*g)*(0.43+0.57*dim);
    c+=color*(0.118+0.52*g+0.146*g*g)*day*(0.76+0.37*mu);
    c+=L.sun*day*(0.075*steam+0.57*rolled+0.081*sq(sat((g-0.61)*3.3)));
    c+=nightStorms(a,lon,nl,wind,g,L);
    c+=L.honey*0.029*gauss(nl/0.19)*(0.44+0.56*g)*sun;
    c+=L.ice*0.18*haze*(0.31+0.65*rimFill+0.42*refl);
    c+=L.sun*0.57*haze*max(0.0,nl)*sun;
    if(y>0.60){
        float a=atan(surfaceP.z,surfaceP.x+1e-7);
        float d=length(surfaceP.xz)-oval(a);
        float power=polarPower()*(0.31+0.68*heard(chord(a),0.061,2.83));
        vec3 local=mix(L.ice,L.gas,0.30+0.25*sin(4.0*a));
        c+=local*(0.164*gauss(d/0.033)+0.104*gauss(d/0.112))*power*smoothstep(0.60,0.84,y);
    }
    if(held>0.0 && seal.z<1.10){
        // ---- the badge. Where it is dark it is the planet: the belts go on through it, and only what stands close about the print is in its shade.
        // What is bright in it lies on the cloud tops, takes the light they take, and burns by itself besides, so it reads on the night side too
        float px=w/SEAL;
        vec4 art=badge_print(seal.xy,px);
        float near=luma(badge_print(seal.xy*0.995,0.045).rgb)+0.8*luma(badge_print(seal.xy*0.99,0.11).rgb);   // how much of it is about here
        vec2 toSun=normalize(vec2(v.lamp.x,v.lamp.y)+1e-4);
        float raised=luma(art.rgb)-luma(badge_print(seal.xy+0.010*toSun,px).rgb);      // the relief of the letters, toward the light
        float top=maximum(art.rgb), inked=art.a*smoothstep(0.012,0.20,top), pulse=0.40*beat()+0.26*release()+0.50*gauss(age()/0.34);
        // Behind the near rings it is faint, in their dark gap too: a scrap of it there would be a flaw in the rings.
        vec2 seen=viewOf(surfaceP,v), plane=vec2(seen.x,-seen.y/v.s);
        inked*=1.0-0.93*step(0.0,plane.y)*window(length(plane),1.17,2.68,0.022);
        float within=low(0.93,1.04,seal.z), rim=gauss((seal.z-1.0)/0.045);
        c*=1.0-within*0.74*smoothstep(0.03,0.42,near);
        // cloud heaped up against its edge, broken, lit by the notes
        c+=mix(L.ice,L.pearl,0.45)*rim*(0.010+0.050*voiceAt(0.12+0.70*(0.5+0.5*seal.y),0.03)+0.04*pulse)*steam;
        vec3 face=art.rgb*(1.7*day*L.sun+0.10*mix(L.gas,L.ice,0.5)*(0.6+0.8*g));
        face+=art.rgb*(0.62+0.16*strength()+pulse)*(0.78+0.40*steam);                 // cloud drifts under the light and stirs it
        face+=mix(L.sun,L.pearl,0.4)*max(raised,0.0)*(0.06+0.60*day);
        // wisps go over the print, more of them toward its edge, and it dims toward the limb as the globe does
        float veil=0.06+0.36*sq(sat(1.35*steam-0.42))*smoothstep(0.10,1.0,seal.z);
        face*=0.55+0.45*sqrt(sat(mu*1.15));
        c=mix(c,face,inked*(1.0-veil));
        c+=L.ice*0.10*haze*within;                                   // the air over it, as over all the globe
    }
    return c;
}
vec3 globe(vec3 c,vec2 q,View v,Light L){
    float d=limb(q,v), w=PIX/v.r;
    vec2 lightDir=normalize(viewOf(v.lamp,v));
    float side=dot(q/max(length(q),0.00001),lightDir);
    float incidence=sq(sat(0.5+0.5*side));
    vec3 sideLight=mix(L.ice,L.sun,incidence);
    float edge=gauss((1.0-side)*5.6);
    float rimGain=0.45+0.76*strength()+0.47*release();
    float air=max(d,0.0);
    c+=sideLight*(0.051+0.22*incidence+0.57*edge)*rimGain*
        (0.74*exp(-65.0*air)+0.27*exp(-12.4*air)+0.039*exp(-3.6*air));
    if(d<w){
        vec3 surf=surface(q,v);
        vec3 n=normalize(surf/vec3(1.0,POLAR*POLAR,1.0));
        c=mix(c,clouds(surf,n,v,L),low(-0.72*w,0.72*w,d));
    }
    c+=sideLight*(0.13+0.25*incidence+edge*1.42)*(0.72+0.43*rimGain)*
        (line(d,0.0043,w)+0.16*gauss(d/0.015));
    return c;
}


// Ringlets. The radial structure is stationary. Clumps and seams of ice
// embedded in it orbit more slowly at larger radii.
float striation(float r,float px){
    float seed=u_seed*29.0+0.32;
    return 0.52*filament(r,23.0,px,seed)+0.69*filament(r,71.0,px,3.2)
         +0.53*filament(r,152.0,px,11.5)+0.51*filament(r,307.0,px,14.6)
         +0.21*filament(r,622.0,px,3.1);
}

// A foreshortened pixel may cover several pitches. Average across its
// width at one time, never down the moving history mipmaps.
float ringNote(float r,float w,float seconds){
    float center=voiceAt(icePitch(r),seconds);
    if(w<0.012) return center;
    float across=voiceAt(icePitch(r-0.341*w),seconds)+voiceAt(icePitch(r+0.341*w),seconds);
    return mix(center,0.37*center+0.315*across,smoothstep(0.012,0.038,w));
}

vec3 rings(vec3 c,vec2 q,View v,Light L,out float cover){
    cover=0.0;
    vec2 disk=vec2(q.x,-q.y/v.s);
    float r=length(disk);
    if(r<1.06||r>3.14) return c;
    float w=PIX/v.r;
    float inFront=(disk.y>0.0)?1.0:smoothstep(-w,w,limb(q,v));
    if(inFront==0.0) return c;
    vec2 axis=disk/r;
    float footprint=w*length(vec2(axis.x,axis.y/v.s));
    float phi=atan(disk.y,disk.x+1e-7);
    vec3 pos=vec3(disk.x,0.0,disk.y);
    float sun=sunshine(pos,v);
    
    float spd=orbitRate(r);
    vec2 sheet=rot(spd*u_clock)*axis;
    // Thin orbiting structures shear faster in the inner rings. Let
    // unresolved ice converge to its mean before it starts to shimmer.
    float shear=footprint*length(vec2(1.0,1.5*spd*u_clock/r));
    float fleck=mix(0.5,tnoise(vec3(72.0*sheet,140.0*r)),low(0.50,1.58,96.0*shear));
    float tide=mix(0.5,tnoise(vec3(18.1*sheet,47.0*r)),low(0.56,1.79,27.0*shear));
    float clouds=mix(0.5,tnoise(vec3(4.4*sheet,12.0*r)),low(0.61,1.81,6.0*shear));
    float m=0.47*fleck+0.28*tide+0.25*clouds;
    float pulse=waveAt(r);
    // A narrow compression of the ice moves with the drop's sunlight.
    float lane=r-0.016*pulse;
    float f=striation(lane,footprint);
    float depth=iceDepth(lane,0.55*footprint);
    float rough=0.71+0.86*f+0.62*(m-0.50);
    float bands=depth*max(0.21,rough);
    float solidIce=smoothstep(0.32,0.70,depth);
    float opacity=mix(1.0-exp(-4.2*bands),1.0-0.086*gauss(bands/0.38),solidIce);
    float dust=(0.029*gauss((lane-1.35)/0.20)+0.044*gauss((lane-2.67)/0.072))
               *(0.4+1.2*tide)+0.011*gauss((lane-2.72)/0.18);
    float guides=1.3*line(lane-1.506,0.0047,footprint)
                +0.65*line(lane-1.762,0.0073,footprint)
                +1.4*line(lane-2.085,0.0073,footprint)
                +0.83*line(lane-2.224,0.0049,footprint)
                +0.65*line(lane-2.417,0.0036,footprint)
                +1.35*line(lane-2.568,0.005,footprint)
                +0.80*line(lane-OUTSIDE,0.004,footprint);
    // A bright note strikes one orbit. Its trail peels round that orbit
    // in both directions, always reading the original pitch.
    float note=ringNote(r,footprint,0.0);
    float struck=sat(2.84*(note-ringNote(r,footprint,0.096)));
    float spark=sq(note)*(0.59+0.76*struck);
    float ahead=0.5+0.5*sin(3.0*phi+1.8*r-0.13*u_clock);
    float echo=ringNote(r,footprint,0.47*ahead);
    float rise=sat(2.2*(echo-ringNote(r,footprint,0.47*ahead+0.092)));
    float glint=sat(1.11*m+0.37*f);
    float facing=dot(axis,normalize(v.lamp.xz));
    float forward=sq(sat(0.5+0.5*facing));
    float shine=gauss((facing-1.0)*6.3);
    float open=release(), e=energy(), attack=beat();
    float gate=(0.79+0.29*e+0.54*open-0.31*drawIn());
    vec3 cold=mix(L.gas,L.ice,smoothstep(1.61,2.48,r));
    vec3 brine=mix(cold,L.pearl,0.42+0.18*f);
    vec3 warmth=mix(L.honey,L.sun,sat(0.49+0.6*f));
    vec3 sand=mix(brine,warmth,sat(0.16+0.74*forward+0.26*f));
    float phase=0.18+0.57*forward+0.37*shine+0.18*sq(axis.x);
    float base=0.094+0.139*depth+0.22*f+0.094*(m-0.5);
    float charge=0.079*note+0.087*echo+0.064*rise;
    float reflection=sq(sat(0.50-0.49*dot(axis,vec2(0.932,0.37))));
    vec3 gleam=mix(cold,L.honey,sat(0.75*forward+0.38*reflection));
    float key=firstLight();
    vec3 solid=sand*sun*phase*max(0.0,base+charge)*gate;
    solid+=cold*(0.025+0.053*echo+0.048*rise)*(0.62+0.38*glint)*gate;
    solid+=mix(cold,L.pearl,0.21)*(0.24+0.76*sun)*
           (0.114*note+0.114*rise+0.065*echo)*(0.35+sq(glint))*gate;
    // The initial strike plays the full circumference. Only the smaller
    // crest persists and travels through the clumps after the attack.
    solid+=gleam*(0.52+0.48*sun)*(0.23*spark+0.18*struck)*(0.35+sq(glint));
    solid+=brine*(0.041+0.071*glint)*attack*(0.41+0.59*sun);
    solid+=L.sun*reflection*reflection*key*sun*(0.021+0.16*sq(sq(glint)));
    vec3 edge=mix(cold,L.sun,0.10+0.79*forward);
    vec3 light=edge*guides*(0.14+0.56*note+0.31*rise+0.15*attack)*
               (0.23+0.77*sun)*(0.38+sq(glint))*gate;
    light+=brine*dust*(0.16+0.43*sun+0.20*echo+0.24*open);
    light+=mix(L.pearl,L.sun,sat(0.25+0.71*forward))*pulse*
           (0.29+0.71*sun)*(0.064+0.56*bands+0.38*guides+1.57*sq(glint)*depth);
    // A sharp, unlit separation between the dense ring and the icy edge.
    solid*=max(0.28,0.84+0.51*f+0.22*low(0.028,0.069,footprint)*cos(63.0*lane+0.5*tide));
    light+=gleam*(0.17*struck+0.28*spark)*depth*(0.28+0.72*sun);
    // Before the globe they hide what is printed on it: even the thin inner ring does.
    if(disk.y>0.0) opacity=mix(opacity,1.0-pow(1.0-sat(opacity),2.2),low(-0.01,0.01,limb(q,v)));
    cover=inFront*sat(opacity+0.86*guides);
    vec3 color=mix(c,solid,opacity)+light;
    return mix(c,color,inFront);
}


// Small bowls in the moon's local rock. Use their slope to catch light
// just inside a shadowed crater. Each bowl fits in its own lattice cell.
vec4 craters(vec3 p,float freq,float blur){
    vec3 gr=p*freq;
    vec3 cell=floor(gr), f=fract(gr)-0.5;
    vec3 C=hash33(cell);
    vec3 local=f-0.34*(C-0.5);
    float r=0.102+0.162*C.y;
    float d=length(local)/r;
    vec3 normal=local/max(0.001,length(local));
    float inside=low(0.48,1.04,d);
    float rim=gauss((d-0.90)/0.16);
    float slant=(0.63*rim*(d-0.87)/0.15-0.42*gauss((d-0.66)/0.27))*low(1.16,1.25,d);
    return vec4(slant*normal,0.26*rim-0.17*inside)*low(0.44,2.6,blur*freq);
}

vec3 stone(vec3 normal,int id,View v,Light L,Satellite m){
    vec3 p=normal;
    float theta=0.049*u_clock+float(id)*7.2+5.1*u_seed;
    p.xz=rot(theta)*p.xz;
    float px=PIX/(m.radius*v.r);
    float rock=fbm3(p*5.5)+0.26*fbm3(p*23.0);
    float ridge=fbm3(13.1*p+vec3(0.0,1.77*rock,0.0));
    float fault=gauss((rock+ridge*0.34-0.89)/0.030);
    float veins=gauss((rock+ridge*0.13-0.614)/0.022);
    float terrain=fbm3(38.0*p+1.8*ridge);
    vec3 slope=vec3(tnoise(24.23*p),tnoise(26.73*p+2.1),tnoise(21.8*p))-0.5;
    vec4 bowls=craters(p+1.31,1.82,px)+craters(p-1.14,3.95,px)+craters(p+3.8,9.27,px);
    vec3 detail=bowls.xyz+0.24*slope;
    detail.xz=rot(-theta)*detail.xz;
    vec3 n=normalize(normal+detail-normal*dot(normal,detail));
    float facing=sat(dot(normal,v.eye));
    float mu=dot(normal,v.lamp);
    float sun=sunshine(m.x+normal*m.radius,v);
    float thin=pow(1.0-facing,2.41);
    float exposure=smoothstep(-0.17,0.11,mu)*sun;
    float albedo=0.22+0.61*rock+0.45*(ridge-0.56)+bowls.w+0.54*(terrain-0.5);
    float lambert=sat(0.89*dot(n,v.lamp)+0.11*mu);
    float note=voiceAt(m.pitch,0.0);
    vec3 facingRing=normalize(-m.x);
    float bounce=sat(0.41+0.69*dot(n,facingRing));
    float close=id==1?1.0:0.0;
    vec3 hue=mix(L.ice,L.pearl,0.26+0.51*rock);
    vec3 day=mix(hue,L.sun,0.37+0.23*fault)*exposure*(0.21*thin+0.86*lambert);
    vec3 night=(0.004*L.night+0.011*L.gas+0.048*hue*bounce)*(1.0+0.65*note+0.51*release());
    vec3 c=(day+night)*max(0.04,albedo)*(1.0-0.37*veins)*(0.62+0.49*terrain);
    c+=L.ice*(0.012+0.037*note)*fault*(1.0-0.75*exposure)*(0.36+close*0.64);
    c+=mix(L.ice,L.sun,exposure)*thin*(0.069+0.46*exposure)*(0.58+0.37*note);
    return c;
}

vec3 moon(vec3 c,vec2 q,int id,View v,Light L){
    Satellite m=satellite(id,v);
    vec2 u=q-viewOf(m.x,v);
    float d=length(u), r=m.radius;
    if(d>r*6.0) return c;
    bool clock=id==0;
    float w=PIX/v.r, note=voiceAt(m.pitch,0.0);
    vec2 pt=u/r;
    float exposed=sat(0.5+0.56*dot(pt/max(0.001,length(pt)),viewOf(v.lamp,v)));
    vec3 halo=mix(L.ice,L.sun,exposed);
    float aura=(clock?0.18:0.046)*(0.52+0.48*note);
    if(d<r+w){
        float z=sqrt(max(0.0,1.0-dot(pt,pt)));
        vec3 n=normalize(vec3(pt.x,v.c*pt.y+v.s*z,-v.s*pt.y+v.c*z));
        vec3 sphere=stone(n,id,v,L,m);
        if(clock) sphere=sphere*1.89+0.068*L.honey;
        float mask=low(-0.71*w,0.71*w,d-r);
        c=mix(c,sphere,mask);
    }
    float side=0.41+sq(exposed);
    float haloWidth=clock?0.022:0.031;
    float haze=0.13*gauss(d/(r*2.35))+gauss((d-r)/haloWidth);
    float intensity=clock?0.83:0.22;
    c+=halo*side*(aura*haze+line(d-r,0.0031,w)*intensity);
    return c;
}

vec3 tracking(vec3 c,vec2 q,View v,Light L){
    float s=trackTilt(v);
    vec2 plane=vec2(q.x,-q.y/s);
    float r=length(plane);
    if(abs(r-MOON_TRACK)>0.24) return c;
    float a=atan(plane.y,plane.x+1e-7);
    float gone=mod(PI-a,TAU);
    float back=TAU*progress()-gone;
    float w=PIX/v.r*length(plane/vec2(1.0,s))/r;
    float trail=smoothstep(0.0,0.037,gone)*smoothstep(0.0,0.011,back);
    float glow=exp(-max(0.0,back)*2.3);
    float h=r-MOON_TRACK;
    float sparkle=tnoise(vec3(188.0*plane/r,0.17*u_clock));
    float wake=line(h,0.0037,w)*(0.026+0.67*glow)+0.082*gauss(h/0.032)*glow;
    c+=L.sun*trail*wake*(0.65+0.66*sparkle);
    return c;
}


// Grazing sunlight. The small, hot flare is occluded by the limb. Only
// the much softer diffraction pattern crosses the silhouette.
vec3 sunrise(vec3 c,vec2 q,View v,Light L){
    float gain=firstLight(), d=limb(q,v), w=PIX/v.r;
    vec2 dir=normalize(viewOf(v.lamp,v));
    vec2 star=dir/length(dir/vec2(1.0,v.axis));
    vec2 u=(q-star)*v.roll;
    float r=length(u);
    vec2 n=u/max(r,0.000001);
    float straight=dot(n,dir*v.roll);
    float rays=fbm3(vec3(6.6*n,0.12*u_clock));
    float fine=tnoise(vec3(55.0*n,0.03*u_clock));
    float lobe=sq(sat(0.5+0.5*straight))*(0.31+0.92*rays);
    float light=smoothstep(-0.035,0.016,d);
    float glint=0.92*gauss(r/0.036)+1.90*gauss(r/0.016);
    float fog=0.17*gauss(r/0.18)+0.048*gauss(r/0.43);
    float longRay=gauss(r/0.67)*(0.035+0.25*sq(rays)*sq(fine))*lobe;
    float reach=0.51+0.18*gain;
    float streak=line(u.y,0.0026,w)*gauss(u.x/reach)*0.115;
    streak+=0.016*gauss(u.y/0.017)*gauss(u.x/0.69);
    vec2 k=rot(0.73)*u;
    streak+=0.11*(line(k.y,0.002,w)+line(k.x,0.002,w))*gauss(r/0.253);
    c+=L.sun*gain*(light*(glint+longRay)+fog*(0.42+0.58*light));
    c+=mix(L.honey,L.pearl,0.46)*gain*streak;
    return c;
}

vec4 scene(vec2 p,vec2 uv){
    View v=camera();
    Light L=lighting();
    vec2 q=v.roll*(p-centerOfSystem())/v.r;
    vec3 c=heavens(p,v,L);
    if(q.y>=0.0) c=tracking(c,q,v,L);
    for(int j=0;j<3;j++) if(satellite(j,v).x.z<0.0) c=moon(c,q,j,v,L);
    c=globe(c,q,v,L);
    float cover;
    c=rings(c,q,v,L,cover);
    if(q.y<0.0) c=tracking(c,q,v,L);
    c=sunrise(c,q,v,L);
    for(int j=0;j<3;j++) if(satellite(j,v).x.z>=0.0) c=moon(c,q,j,v,L);
    return vec4(max(c,0.0),0.0);                            // the badge is in the picture: none is laid over it
}
#else
// The plane itself is drawn with coverage. The scattered light from loose
// ice above and below it is added in this pass. No screen-aligned sprites.
const int SAIL = 327680;  // 4096 meridians x 80 points
const int LOOPS = 458752; // 16 fine strands x 8192 points
const int WIRE = 475136;  // one live acoustic trace in the dark division
const int FLECK = 544768; // grains travelling within the rings

vec3 onRing(float r,float a,float y){ return vec3(r*cos(a),y,r*sin(a)); }

// A note enters the ice sheet at its foot. Each meridian has one pitch.
// Older sound is farther along a bowed line. Ripples travel at a fixed
// rate even while the material itself slows down coming out of a drop.
void sail(int id,View v,Light L,out vec3 x,out float size,out vec3 rgb){
    bool fiber=id>=SAIL;
    int i=fiber?(id-SAIL)%8192:id%4096;
    int j=fiber?(id-SAIL)/8192:id/4096;
    vec3 h=hash23(vec2(float(id),831.0*u_seed));
    float a=TAU*(float(i)+(fiber?0.0:h.y-0.5))/(fiber?8192.0:4096.0);
    float t=u_clock;
    float k=float(j);
    float twist=sin(4.0*a-0.15*t+2.41*k);
    float trail=fiber?0.052+0.050*k+0.021*twist:(k+0.81*h.z)/80.0;
    float s=sin(a), co=cos(a);
    float phase=0.3*t+u_seed*TAU;
    float f=0.473+0.428*co+0.029*sin(phase+3.0*a);
    wf_ear=ear(co);
    float secs=0.47*trail;
    float body=bendAt(f,secs*0.47);
    float tip=voiceAt(f,secs);
    float impulse=sat(2.7*(tip-voiceAt(f,secs+0.095)));
    float loft=highPoint(a,0.86*trail);
    float strength=energy(), chorus=release();
    float wave=gauss((age()-1.32-secs)*5.1);
    float field=(0.67+0.27*strength+0.49*chorus-0.39*drawIn());
    float stage=0.097+0.139*field+0.041*late()*chorus;
    float want=stage*(0.17+0.96*loft)*(0.32+1.68*body)+0.092*wave;
    float extent=want*inversesqrt(1.0+sq(want/0.59));
    float horizon=sin(trail*2.07);
    float sprout=horizon*extent;
    float yaw=0.203*trail+trail*trail*(0.143+0.069*sin(4.0*a-0.37*t));
    float center=a+yaw;
    float sep=0.047*sin(7.0*center-0.36*t+2.0*trail);
    float curl=0.063*cos(13.0*center+3.0*trail+0.2*t);
    float lip=(0.016+0.055*field)*(0.27+0.70*body);
    float r=2.568+0.047*trail+lip*horizon+sprout*(0.14+0.35*abs(co));
    float y=-sin(center)*sprout+trail*(sep+curl)*body;
    float grain=(fiber?0.0:sq(h.x)*(h.y-0.5))*trail;
    y+=0.48*grain*sprout;
    y+=trail*0.018*sin(23.0*center-0.27*t+3.41*trail)*body;
    r+=grain*0.13;
    y+=grain*0.085;
    x=onRing(r,center,y);
    float face=0.42+0.58*abs(s);
    float hairs=tnoise(vec3(47.0*co,47.0*s,0.23*t+trail));
    float strand=0.28+0.65*sq(hairs)+1.09*sq(tnoise(vec3(178.0*co,178.0*s,1.42+trail-0.062*t)));
    float slash=0.5+0.5*cos(11.0*a+phase+5.0*trail);
    float edge=gauss((trail-0.83)/0.058);
    float energyHere=(0.010+0.098*body+0.97*tip+1.21*impulse+0.77*wave)
                    *(0.41+0.59*loft)*field*face*(0.52+0.48*abs(s));
    energyHere*=1.0+0.72*(1.0-strength);
    vec3 frost=mix(L.gas,L.ice,sat(0.19+0.41*slash+0.24*co+0.26*late()));
    vec3 col=mix(frost,L.sun,0.93*sq(sat(0.27-0.79*co))*(0.68+0.32*hairs));
    col=mix(col,L.pearl,0.43*impulse+0.23*wave);
    if(fiber){
        float factor=0.019+0.98*sq(sq(sin(k*2.83+0.55+0.4*slash)));
        size=0.00248+0.00074*factor;
        rgb=col*energyHere*(0.04+0.15*strand)*factor*low(0.79,1.13,trail);
    }else{
        size=0.00178+0.0027*sq(h.z)+0.0012*edge;
        float ice=0.05+0.32*sq(h.y)+1.31*sq(sq(sq(h.x)));
        // A small share of grains scatter a broader halo.
        if(h.y<0.14){ size*=2.57; ice*=0.29; }
        rgb=col*energyHere*ice*strand*(0.18+0.22*edge)*low(0.73,1.0,trail);
    }
}

void stringOfIce(int id,View v,Light L,out vec3 x,out float size,out vec3 rgb){
    float a=TAU*float(id-LOOPS)/16384.0;
    float s=sin(a), co=cos(a);
    wf_ear=ear(co);
    float u=0.5+0.5*co;
    vec2 w=textureLod(u_wave,vec2(u,0.5),0.0).rg;
    vec2 shoulder=textureLod(u_wave,vec2(u+0.0021,0.5),0.0).rg+
                  textureLod(u_wave,vec2(u-0.0021,0.5),0.0).rg;
    vec2 trace=0.62*w+0.19*shoulder;
    float level=0.012+0.017*strength()+0.046*release();
    float height=s*level*(s>0.0?trace.r:trace.g)*low(0.63,1.10,abs(co));
    x=onRing(2.152,a,height);
    float note=voiceAt(0.04+0.87*u,0.0);
    float sun=sunshine(x,v);
    size=0.00255+0.0017*abs(height)/level;
    rgb=mix(L.ice,L.sun,0.5-0.42*co)*(0.28+0.72*sun)*(0.048+0.12*note+0.13*release())*
        (0.23+0.77*abs(s))*(1.0+0.74*waveAt(2.152));
}

void scatter(int id,View v,Light L,out vec3 x,out float size,out vec3 rgb){
    vec3 h=hash23(vec2(float(id),732.0*u_seed));
    vec3 k=hash23(vec2(float(id),541.0+31.0*u_seed));
    float r=1.19+1.38*h.x;
    if(k.y<0.39) r=OUTSIDE+(h.x-0.5)*sq(k.z)*0.132;
    float theta=TAU*h.z+u_clock*orbitRate(r);
    float shock=waveAt(r), open=release();
    float pitch=icePitch(r);
    wf_ear=ear(cos(theta));
    float note=voiceAt(pitch,k.x*0.17);
    float hgt=(0.016+0.044*sq(k.z)*open+0.087*shock)*(h.y-0.5);
    x=onRing(r,theta,hgt);
    float sun=sunshine(x,v);
    float twinkle=0.25+0.75*sq(sq(sin(1.8*u_clock+TAU*k.y)));
    float sparkle=sq(sq(k.x))*(0.14+0.81*note+0.63*shock+0.27*u_hit);
    vec3 col=mix(L.ice,L.sun,sat(sun*(0.48-0.43*cos(theta))));
    size=0.0011+0.0027*sq(k.x);
    rgb=col*sparkle*twinkle*(0.15+0.85*sun)*(0.43+0.91*open);
}

// The aurora's foot lies *on* the oblate globe. Rays follow the field
// above that foot. Wind combs the tips over while the cloud underneath
// stays put. The back of the oval can rise into view over the pole.
void curtain(int id,View v,Light L,out vec3 x,out float width,out vec3 rgb){
    int j=id/2048;
    vec3 h=hash23(vec2(float(id),u_seed*99.0));
    float a=TAU*(float(id%2048)+h.x*0.56)/2048.0;
    float t=u_clock;
    float height=(float(j)+0.91*h.z)/123.0;
    float phi=a+0.37*sin(2.0*a+t*0.21);
    float arc=0.54+0.29*sin(phi*3.0-0.33*t)+0.17*cos(5.0*a+0.15*t+u_seed);
    float pitch=chord(a);
    wf_ear=ear(0.45*cos(a));
    float sec=0.47*height;
    float note=voiceAt(pitch,sec);
    float prev=voiceAt(pitch,sec+0.094);
    float trail=heard(pitch,sec+0.073,2.4);
    float faded=heard(pitch,sec+0.187,3.1);
    float flare=sat(2.40*(note-prev));
    float live=0.19*note+0.12*prev+0.48*sq(trail)+0.21*sq(faded);
    float lift=polarPower();
    float curtain=0.51+0.49*sin(3.0*a+u_seed*7.0+0.14*t);
    float reach=(0.074+0.18*live+0.10*flare)*(0.77+0.55*arc)*lift;
    float r=oval(a);
    float foot=POLAR*sqrt(1.0-r*r);
    float root=0.42*height;
    float spread=1.0+1.24*root;
    float radius=(r+(h.y-0.5)*(0.021+0.070*height))*spread;
    float az=a+root*(0.53+0.23*sin(a*2.0+0.27*t))+0.061*sq(height)*sin(5.0*a-t*0.36);
    x=onRing(radius,az,foot+root);
    vec2 q=viewOf(x,v);
    float side=limb(q,v);
    float blocked=1.0;
    if(side<0.0) blocked=smoothstep(-0.009,0.016,dot(x-surface(q,v),v.eye));
    float density=sq(tnoise(vec3(23.0*cos(a),23.0*sin(a),2.91+0.19*t)))
                 +0.54*sq(tnoise(vec3(90.0*cos(a),90.0*sin(a),0.08*t+height)));
    float tall=exp(-height/max(0.016,reach))*low(0.67,1.0,height);
    float daylight=0.55+0.45*smoothstep(-0.86,0.48,cos(a));
    float flutter=0.43+0.57*sq(sin(phi*7.0+0.33*t+0.44*height));
    float current=0.084+0.40*live+0.24*flare+0.06*u_syllable*live;
    float hit=gauss((age()-0.02-sec)/0.13);
    vec3 air=mix(L.ice,L.gas,sat(0.67*height+0.32*curtain));
    vec3 hue=mix(air,L.pearl,0.23*gauss(height/0.085)+0.12*flare);
    float intensity=tall*current*(0.43+0.57*arc)*(0.071+0.57*density)*flutter;
    float footlight=gauss(height/0.042)*(0.064+0.093*note)*(0.51+density);
    intensity+=footlight+0.031*gauss(height/0.28)*live;
    intensity+=hit*tall*0.14*density;
    // Keep the folded horizon transparent along a near-tangent ray.
    float horizon=smoothstep(0.0,0.54,abs(sin(a)));
    intensity*=0.25+0.75*horizon;
    width=0.0030+0.003*height;
    if(h.x<0.175){ width*=3.2; intensity*=0.16; }
    rgb=hue*intensity*(0.321*lift)*daylight*blocked;
}

// Along the magnetic field. Each tube joins an orbit carrying one pitch
// to the polar oval. In a build the stream reaches the aurora. The drop
// shuts the source and the last light finishes its journey.
const int FIELD=796672;
void arc(int id,View v,Light L,out vec3 x,out float width,out vec3 rgb){
    int tube=id/(18*768);
    int strand=(id/768)%18;
    vec3 pattern=hash23(vec2(float(tube),311.0*u_seed));
    vec3 h=hash23(vec2(float(tube*18+strand),81.0*u_seed));
    vec3 mote=hash23(vec2(float(id),721.0*u_seed));
    float side=tube<8?1.0:-1.0;
    float group=(float(tube%8)+0.63*pattern.y)/8.0;
    float t=u_clock, along=(float(id%768)+mote.x*0.27)/768.0;
    float a0=0.51*sin(0.139*t+TAU*pattern.z)+0.21*sin(0.21*t+group*7.3);
    float turn=side>0.0?0.0:PI;
    float bow=sin(PI*along);
    float spread=0.006+0.049*bow;
    float a=turn+side*(mix(a0,0.22+0.94*group,sq(along))
                        +bow*0.23*sin(t*0.23+pattern.x*7.0+along*5.1)
                        +spread*(h.x-0.5));
    float origin=mix(1.54,2.55,group)+0.038*(h.y-0.5);
    float freq=icePitch(origin);
    wf_ear=side;
    float travel=0.76+0.27*group;
    float seconds=along*travel;
    float level=heard(freq,seconds,1.25);
    float behind=heard(freq,seconds+0.109,1.43);
    float note=sq(sat((level-0.39)/0.51));
    float sharp=sat((level-behind)*4.32);
    float attack=note*(0.22+1.25*sharp);
    float cap=oval(a);
    float foot=POLAR*sqrt(1.0-cap*cap);
    float reach=0.43+0.28*group+0.064*sin(6.2*pattern.y+0.18*t);
    float g=0.5-0.5*cos(PI*along);
    float r=mix(origin,cap,g)+0.063*bow;
    float y=foot*g+reach*bow;
    vec2 jitter=(h.yz-0.5)*(0.074+0.027*sin(0.69*t+14.5*along+h.x*9.1));
    float widthT=sin(PI*along);
    r+=jitter.y*widthT;
    y+=jitter.x*widthT;
    if(strand>=5){
        y+=0.088*(mote.y-0.5)*widthT;
        r+=0.086*(mote.z-0.5)*widthT;
    }
    x=onRing(r,a,y);
    vec2 q=viewOf(x,v);
    float visible=1.0;
    if(limb(q,v)<0.0) visible=smoothstep(-0.008,0.016,dot(x-surface(q,v),v.eye));
    float wind=drawIn();
    float reachNow=0.086+0.63*wind+0.18*release();
    float envelope=0.17+0.83*low(0.07,0.62,along-reachNow);
    float peak=0.12+0.88*sq(sat(0.51+0.52*sin(0.48*t+TAU*pattern.x)));
    float voltage=(0.009+0.24*attack)*(0.39+0.46*peak+0.15*pattern.z);
    voltage*=0.25+0.32*energy()+4.5*sq(wind)+0.34*release();
    float bead=gauss((age()-0.92*(1.0-along))/0.088);
    float lit=(voltage*envelope+0.096*bead*peak)*(0.35+0.65*bow);
    lit*=low(0.923,1.0,along)*smoothstep(0.0,0.024,along)*visible;
    vec3 col=mix(side<0.0?L.honey:L.ice,L.gas,0.70*along);
    col=mix(col,L.pearl,sat(0.19+0.66*sharp));
    width=0.0028+0.0016*h.x;
    if(strand<5){
        rgb=col*lit*(0.24+0.70*sq(h.z));
        if(strand==2){ width*=2.8; rgb*=0.29; }
    }else{
        rgb=col*lit*sq(sq(mote.x))*(0.19+0.76*h.z);
    }
}

void particle(int id,out vec2 p,out float radius,out vec3 light){
    View v=camera();
    Light L=lighting();
    vec3 x;
    float width;
    if(id<LOOPS) sail(id,v,L,x,width,light);
    else if(id<WIRE) stringOfIce(id,v,L,x,width,light);
    else if(id<FLECK) scatter(id,v,L,x,width,light);
    else if(id<FIELD) curtain(id-FLECK,v,L,x,width,light);
    else arc(id-FIELD,v,L,x,width,light);
    vec2 q=viewOf(x,v);
    p=screen(x,v);
    radius=v.r*width;
    if(id<FLECK && x.z<0.0) light*=smoothstep(-width,width,limb(q,v));
    for(int i=0;i<3;i++){
        Satellite m=satellite(i,v);
        if(dot(m.x-x,v.eye)>0.0)
            light*=smoothstep(-width,width,length(viewOf(m.x,v)-q)-m.radius);
    }
    if(maximum(light)<0.0004) radius=0.0;
}
#endif
