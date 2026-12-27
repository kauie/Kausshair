#include <assert.h>
#include "recoil.h"

int main(void){
    RecoilState r={0};
    double x,y;
    assert(recoil_profile(0).y==0);
    assert(recoil_profile(5).y==-60);
    // Screen-space averages from the sampled recordings, in 1080p pixels.
    const double samples[][3]={{.2,-.6,13.2},{.4,-.9,-6.6},{.6,9.6,-44.0},
        {.8,1.2,-52.7},{1.0,-.8,-61.4},{1.2,-17.3,-65.5}};
    for(unsigned i=0;i<sizeof(samples)/sizeof(samples[0]);i++){
        RecoilPoint p=recoil_profile(samples[i][0]);
        assert(hypot(p.x-samples[i][1],p.y-samples[i][2])<16);
    }
    r.pressed=1;
    recoil_tick(&r,.6);
    recoil_offset(&r,1,&x,&y);
    assert(fabs(y+44)<.0001 && fabs(x-8)<.0001);
    recoil_offset(&r,2,&x,&y);
    assert(fabs(y+88)<.0001 && fabs(x-16)<.0001);
    recoil_tick(&r,.2);
    recoil_offset(&r,1,&x,&y);
    assert(fabs(x-4)<.0001 && fabs(y+54)<.0001);
    r.pressed=0;
    recoil_tick(&r,.2);
    assert(r.age>.54 && r.age<.56);
    r.pressed=1;
    recoil_tick(&r,.1);
    assert(r.age>.64 && r.age<.66);
    r.pressed=0;
    recoil_tick(&r,2);
    assert(r.age==0);
    recoil_reset(&r);
    assert(!r.pressed && r.age==0);
    return 0;
}
