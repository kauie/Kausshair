#include <assert.h>
#include "recoil.h"

int main(void){
    RecoilState r={0};
    double x,y;
    assert(recoil_profile(0,0,0).y==0);
    assert(recoil_profile(5,0,0).y==-60);
    assert(recoil_profile(5,1,0).y==-47);
    // Screen-space averages from the sampled recordings, in 1080p pixels.
    const double samples[][3]={{.2,-.6,13.2},{.4,-.9,-6.6},{.6,9.6,-44.0},
        {.8,1.2,-52.7},{1.0,-.8,-61.4},{1.2,-17.3,-65.5}};
    for(unsigned i=0;i<sizeof(samples)/sizeof(samples[0]);i++){
        RecoilPoint p=recoil_profile(samples[i][0],0,0);
        assert(hypot(p.x-samples[i][1],p.y-samples[i][2])<16);
    }
    r.pressed=1;
    recoil_tick(&r,.6,0);
    recoil_offset(&r,0,0,1,&x,&y);
    assert(fabs(y+44)<.0001 && fabs(x-8)<.0001);
    recoil_offset(&r,0,0,2,&x,&y);
    assert(fabs(y+88)<.0001 && fabs(x-16)<.0001);
    recoil_offset(&r,1,0,1,&x,&y);
    assert(fabs(y+27)<.0001 && fabs(x-7)<.0001);
    recoil_tick(&r,.2,0);
    recoil_offset(&r,0,0,1,&x,&y);
    assert(fabs(x-4)<.0001 && fabs(y+54)<.0001);
    r.pressed=0;
    recoil_tick(&r,.2,0);
    assert(r.age>.54 && r.age<.56);
    r.pressed=1;
    recoil_tick(&r,.1,0);
    assert(r.age>.64 && r.age<.66);
    r.pressed=0;
    recoil_tick(&r,2,0);
    assert(r.age==0);
    recoil_reset(&r);
    assert(!r.pressed && r.age==0);
    // Approximate one-second screen-space means from the supplied recordings.
    const double reference[][2]={{-52.3,-15.0},{-44.3,-17.7},{-33.3,-27.2},{-37.9,-29.6},{-43.1,-37.7},{-30.6,-24.2}};
    for(int weapon=1;weapon<7;weapon++){
        double duration=recoil_duration(weapon);
        assert(fabs(recoil_profile(1,0,weapon).y-reference[weapon-1][0])<6);
        assert(fabs(recoil_profile(1,1,weapon).y-reference[weapon-1][1])<6);
        RecoilPoint standing=recoil_profile(duration,0,weapon), crouching=recoil_profile(duration,1,weapon);
        assert(standing.y<0 && crouching.y<0);
        assert(hypot(standing.x-crouching.x,standing.y-crouching.y)>1);
        RecoilPoint end=recoil_profile(duration+10,0,weapon);
        assert(end.x==standing.x && end.y==standing.y);
        recoil_reset(&r);r.pressed=1;recoil_tick(&r,duration+5,weapon);
        assert(fabs(r.age-duration)<.0001);
        r.pressed=0;recoil_tick(&r,1,weapon);assert(r.age==0);
    }
    return 0;
}
