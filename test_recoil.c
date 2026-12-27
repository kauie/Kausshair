#include <assert.h>
#include "recoil.h"

int main(void){
    RecoilState r={0};
    double x,y,before;
    assert(recoil_profile(0)==0);
    assert(recoil_profile(5)==135);
    r.pressed=1;
    recoil_tick(&r,.6);
    recoil_offset(&r,1,.25,&x,&y);
    assert(y==-120 && x==0);
    before=y;
    recoil_move(&r,8,40);
    recoil_offset(&r,1,.25,&x,&y);
    assert(x==2 && y>before && y<0);
    r.pressed=0;
    recoil_tick(&r,.2);
    assert(r.age>.34 && r.age<.36);
    assert(r.mouse_y>23 && r.mouse_y<24);
    r.pressed=1;
    recoil_tick(&r,.1);
    assert(r.age>.44 && r.age<.46);
    r.pressed=0;
    recoil_tick(&r,2);
    assert(r.age==0 && r.mouse_x==0 && r.mouse_y==0);
    recoil_reset(&r);
    assert(!r.pressed && r.age==0);
    r.pressed=1;
    recoil_move(&r,20,30);
    r.pressed=0;
    recoil_tick(&r,.01);
    assert(r.mouse_x==0 && r.mouse_y==0);
    return 0;
}
