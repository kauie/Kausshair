#define UNICODE
#define _UNICODE
#undef _WIN32_WINNT
#define _WIN32_WINNT 0x0A00
#define WINVER 0x0A00
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <commctrl.h>
#include <commdlg.h>
#include <shellapi.h>
#include <shlobj.h>
#include <math.h>
#include <wchar.h>
#include <stdlib.h>
#include <dwmapi.h>
#include <stddef.h>
#include "recoil.h"

typedef struct {
    int version, shape, size, stroke, gap, opacity, outline, dx, dy, visible, key;
    COLORREF fill, edge;
    WCHAR display[CCHDEVICENAME];
    int dot,theme,guideKey,guideGain; // Retain guideGain for saved-settings compatibility.
    int crouchKey,crouchToggle;
    int weapon,cycleKey,previousKey;
} Settings;
static const Settings defaults={1,0,21,2,4,100,1,0,0,1,0x0343,RGB(255,255,255),0,L"",0,0,0x0352,100,VK_LSHIFT,0,0,0x0347,0x0346};
static Settings s;
static WCHAR path[MAX_PATH], temp[MAX_PATH];
static HWND panel, overlay, marker, notice;
static RECT monitor;
static BOOL syncing, saved;
static UINT taskbar;
static NOTIFYICONDATAW tray={sizeof(tray)};
static COLORREF palette[16];
static HINSTANCE instance;
static BOOL guideEnabled;
static BOOL markerShown;
static int markerX,markerY;
static RecoilState recoil;
static ULONGLONG guideTime;
static BOOL crouched,crouchDown;
static const WCHAR *weaponNames[]={L"Stinger",L"Ares (ADS)",L"Odin (ADS)",L"Spectre",L"Phantom",L"Vandal",L"Frenzy"};
#define WEAPON_COUNT 7

static BOOL validCrouchKey(int key){
    return (key>=VK_LSHIFT && key<=VK_RMENU) || (key>='A' && key<='Z') || (key>='0' && key<='9');
}
static void crouchUpdate(BOOL down){
    if(s.crouchToggle){if(down && !crouchDown)crouched=!crouched;}
    else crouched=down;
    crouchDown=down;
    SetDlgItemTextW(panel,221,!guideEnabled?L"Enable spray guide to detect crouch":
        crouched?L"Crouching detected; crouch guide active":L"Standing; standing guide active");
}

static void save(void){
    HANDLE f=CreateFileW(temp,GENERIC_WRITE,0,NULL,CREATE_ALWAYS,FILE_ATTRIBUTE_NORMAL,NULL);
    DWORD bytes=0;
    saved=FALSE;
    if(f!=INVALID_HANDLE_VALUE){
        BOOL ok=WriteFile(f,&s,sizeof(s),&bytes,NULL);
        CloseHandle(f);
        saved=ok && bytes==sizeof(s) && MoveFileExW(temp,path,MOVEFILE_REPLACE_EXISTING|MOVEFILE_WRITE_THROUGH);
    }
    SetDlgItemTextW(panel,121,saved?L"":L"Settings could not be saved.");
}
static BOOL readSettings(HANDLE f,Settings *result){
    Settings t=defaults;DWORD n;
    if(ReadFile(f,&t,sizeof(t),&n,NULL) && (n==sizeof(t) || n==offsetof(Settings,dot) || n==offsetof(Settings,guideKey) || n==offsetof(Settings,crouchKey) || n==offsetof(Settings,weapon) || n==offsetof(Settings,previousKey)) &&
       t.dot>=0 && t.dot<=1 && t.theme>=0 && t.theme<=2 && t.guideGain>=10 && t.guideGain<=400 && t.version==1 &&
       validCrouchKey(t.crouchKey) && t.crouchToggle>=0 && t.crouchToggle<=1 &&
       t.weapon>=0 && t.weapon<WEAPON_COUNT &&
       t.shape>=0 && t.shape<5 && t.size>=2 && t.size<=128 && t.stroke>=1 && t.stroke<=32 &&
       t.gap>=0 && t.gap<=126 && t.opacity>=1 && t.opacity<=100 &&
       t.dx>=-8192 && t.dx<=8192 && t.dy>=-8192 && t.dy<=8192 && !t.display[CCHDEVICENAME-1]){
        *result=t;return TRUE;
    }
    return FALSE;
}
static void load(void){
    s=defaults;
    if(FAILED(SHGetFolderPathW(NULL,CSIDL_LOCAL_APPDATA,NULL,0,path)))return;
    if(wcslen(path)>MAX_PATH-32)return;
    wcscat(path,L"\\Kausshair");
    CreateDirectoryW(path,NULL);
    wcscat(path,L"\\settings.bin");
    wcscpy(temp,path); wcscat(temp,L".tmp");
    HANDLE f=CreateFileW(path,GENERIC_READ,FILE_SHARE_READ,NULL,OPEN_EXISTING,0,NULL);
    if(f==INVALID_HANDLE_VALUE && GetLastError()==ERROR_FILE_NOT_FOUND){
        WCHAR old[MAX_PATH];
        if(SUCCEEDED(SHGetFolderPathW(NULL,CSIDL_LOCAL_APPDATA,NULL,0,old)) && wcslen(old)<MAX_PATH-30){
            wcscat(old,L"\\Centerline\\settings.bin");
            f=CreateFileW(old,GENERIC_READ,FILE_SHARE_READ,NULL,OPEN_EXISTING,0,NULL);
        }
    }
    if(f==INVALID_HANDLE_VALUE)return;
    readSettings(f,&s);
    CloseHandle(f);
}
static BOOL CALLBACK addMonitor(HMONITOR m,HDC dc,LPRECT rect,LPARAM data){
    MONITORINFOEXW info={sizeof(info)};
    GetMonitorInfoW(m,(MONITORINFO*)&info);
    HWND list=GetDlgItem(panel,109);
    int i=(int)SendMessageW(list,CB_ADDSTRING,0,(LPARAM)info.szDevice);
    if(!wcscmp(info.szDevice,s.display) || (!s.display[0] && (info.dwFlags&MONITORINFOF_PRIMARY))){
        SendMessageW(list,CB_SETCURSEL,i,0); monitor=info.rcMonitor;
    }
    return TRUE;
}
static void displays(void){
    HWND list=GetDlgItem(panel,109);
    SendMessageW(list,CB_RESETCONTENT,0,0);
    EnumDisplayMonitors(NULL,NULL,addMonitor,0);
    if(SendMessageW(list,CB_GETCURSEL,0,0)==CB_ERR && s.display[0]){
        s.display[0]=0; displays();
    }
}
// Signed distance to a ring, or four rectangular arms with a central opening.
static double shapeDistance(const Settings *v,double x,double y){
    double half=v->size*.5, width=fmin(v->stroke,v->size)*.5;
    if(v->shape==3)return hypot(x,y)-half;
    if(v->shape==4 && y<0){
        double u=fmax(fabs(x)-half,fmin(v->gap*.5,half-.5)-fabs(x)), b=-y-width;
        return fmin(fmax(u,b),0)+hypot(fmax(u,0),fmax(b,0));
    }
    if(v->shape==2)return fabs(hypot(x,y)-(half-width))-width;
    if(v->shape==1){double a=(x+y)*.7071067812; y=(x-y)*.7071067812; x=a;}
    double major=fmax(fabs(x),fabs(y)), minor=fmin(fabs(x),fabs(y));
    double gap=fmin(v->gap*.5,half-.5);
    double u=fmax(major-half,gap-major), side=minor-width;
    return fmin(fmax(u,side),0)+hypot(fmax(u,0),fmax(side,0));
}
static double distanceToInk(const Settings *v,double x,double y){
    double d=shapeDistance(v,x,y);
    if(v->dot && v->shape!=3)d=fmin(d,hypot(x,y)-fmin(v->size,v->stroke)*.5);
    return d;
}
static void guideReset(void){
    recoil_reset(&recoil);
    if(marker && markerShown)ShowWindow(marker,SW_HIDE);
    markerShown=FALSE;
}
static void guideAdvance(void){
    ULONGLONG now=GetTickCount64();
    if(guideTime)recoil_tick(&recoil,(now-guideTime)/1000.0,s.weapon);
    guideTime=now;
}
static void guideDraw(void){
    if(!marker)return;
    if(!guideEnabled || !recoil.pressed || !s.visible){
        if(markerShown)ShowWindow(marker,SW_HIDE);
        markerShown=FALSE;return;
    }
    double x,y,scale=(monitor.bottom-monitor.top)/1080.0;
    recoil_offset(&recoil,crouched,s.weapon,scale,&x,&y);
    int cx=monitor.left+(monitor.right-monitor.left)/2+s.dx;
    int cy=monitor.top+(monitor.bottom-monitor.top)/2+s.dy;
    int px=cx+(int)round(x)-5,py=cy+(int)round(y)-5;
    if(!markerShown || px!=markerX || py!=markerY){
        SetWindowPos(marker,HWND_TOPMOST,px,py,0,0,SWP_NOSIZE|SWP_NOACTIVATE|SWP_SHOWWINDOW);
        markerX=px;markerY=py;markerShown=TRUE;
    }
}
static BOOL guideEnable(BOOL enable){
    RAWINPUTDEVICE device={0x01,0x02,enable?(RIDEV_INPUTSINK|RIDEV_DEVNOTIFY):RIDEV_REMOVE,enable?panel:NULL};
    if(enable && !RegisterRawInputDevices(&device,1,sizeof(device))){
        SetDlgItemTextW(panel,121,L"Could not enable mouse input.");
        CheckDlgButton(panel,136,FALSE);return FALSE;
    }
    if(!enable)RegisterRawInputDevices(&device,1,sizeof(device));
    guideEnabled=enable;
    crouched=FALSE;crouchDown=FALSE;
    crouchUpdate(FALSE);
    guideReset();guideTime=GetTickCount64();
    if(enable && !SetTimer(panel,2,16,NULL)){
        RAWINPUTDEVICE remove={0x01,0x02,RIDEV_REMOVE,NULL};
        RegisterRawInputDevices(&remove,1,sizeof(remove));
        guideEnabled=FALSE;crouchUpdate(FALSE);CheckDlgButton(panel,136,FALSE);
        SetDlgItemTextW(panel,121,L"Could not start the spray guide.");return FALSE;
    }
    if(!enable)KillTimer(panel,2);
    CheckDlgButton(panel,136,enable);
    return TRUE;
}
static void guideInput(const RAWMOUSE *mouse){
    USHORT flags=mouse->usButtonFlags;
    if(!(flags&(RI_MOUSE_LEFT_BUTTON_DOWN|RI_MOUSE_LEFT_BUTTON_UP)))return;
    guideAdvance();
    if(flags&RI_MOUSE_LEFT_BUTTON_DOWN)recoil.pressed=1;
    if(flags&RI_MOUSE_LEFT_BUTTON_UP)recoil.pressed=0;
    guideDraw();
}
static BOOL makeMarker(void){
    const int side=11;
    DWORD pixels[121];
    for(int y=0;y<side;y++)for(int x=0;x<side;x++){
        double d=hypot(x-5,y-5);
        pixels[y*side+x]=d<=2?0xffffc1ed:(d<=4?0xff151019:0);
    }
    BITMAPINFO bi={0};bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER);
    bi.bmiHeader.biWidth=side;bi.bmiHeader.biHeight=-side;bi.bmiHeader.biPlanes=1;bi.bmiHeader.biBitCount=32;
    HDC dc=CreateCompatibleDC(NULL);void *bits=NULL;BOOL made=FALSE;
    if(!dc)return FALSE;
    HBITMAP bm=CreateDIBSection(dc,&bi,DIB_RGB_COLORS,&bits,NULL,0);
    if(bm){
        memcpy(bits,pixels,sizeof(pixels));HGDIOBJ old=SelectObject(dc,bm);
        POINT pos={0,0},origin={0};SIZE size={side,side};
        BLENDFUNCTION blend={AC_SRC_OVER,0,255,AC_SRC_ALPHA};
        made=UpdateLayeredWindow(marker,NULL,&pos,&size,dc,&origin,0,&blend,ULW_ALPHA);
        SelectObject(dc,old);DeleteObject(bm);
    }
    DeleteDC(dc);return made;
}
static void draw(void){
    InvalidateRect(GetDlgItem(panel,120),NULL,FALSE);
    if(!s.visible){ShowWindow(overlay,SW_HIDE);guideReset();return;}
    int w=s.size+6,h=w;
    // Match the bitmap parity to each display axis for exact geometric centering.
    w+=(w^(monitor.right-monitor.left))&1;
    h+=(h^(monitor.bottom-monitor.top))&1;
    POINT pos={monitor.left+(monitor.right-monitor.left-w)/2+s.dx,
               monitor.top+(monitor.bottom-monitor.top-h)/2+s.dy},origin={0};
    SIZE size={w,h};
    BITMAPINFO bi={0}; bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER);
    bi.bmiHeader.biWidth=w;bi.bmiHeader.biHeight=-h;bi.bmiHeader.biPlanes=1;bi.bmiHeader.biBitCount=32;
    HDC dc=CreateCompatibleDC(NULL); DWORD *pixels=NULL;
    HBITMAP bm=CreateDIBSection(dc,&bi,DIB_RGB_COLORS,(void**)&pixels,NULL,0);
    if(bm){
        HGDIOBJ old=SelectObject(dc,bm);
        for(int y=0;y<h;y++)for(int x=0;x<w;x++){
            double d=distanceToInk(&s,x+.5-w*.5,y+.5-h*.5);
            double fill=fmin(1,fmax(0,.5-d));
            double alpha=fmin(1,fmax(0,.5+s.outline-d)),edge=alpha-fill;
            DWORD r=(DWORD)round(GetRValue(s.fill)*fill+GetRValue(s.edge)*edge);
            DWORD g=(DWORD)round(GetGValue(s.fill)*fill+GetGValue(s.edge)*edge);
            DWORD b=(DWORD)round(GetBValue(s.fill)*fill+GetBValue(s.edge)*edge);
            pixels[y*w+x]=((DWORD)round(alpha*255)<<24)|(r<<16)|(g<<8)|b;
        }
        BLENDFUNCTION blend={AC_SRC_OVER,0,(BYTE)(255*s.opacity/100),AC_SRC_ALPHA};
        UpdateLayeredWindow(overlay,NULL,&pos,&size,dc,&origin,0,&blend,ULW_ALPHA);
        SelectObject(dc,old);DeleteObject(bm);
        SetWindowPos(overlay,HWND_TOPMOST,0,0,0,0,SWP_NOSIZE|SWP_NOMOVE|SWP_NOACTIVATE|SWP_SHOWWINDOW);
    }
    DeleteDC(dc);
    guideDraw();
}
static BOOL bindKey(int id,int key){
    UINT flags=HIBYTE(key);
    return !LOBYTE(key) || RegisterHotKey(panel,id,MOD_NOREPEAT|((flags&HOTKEYF_ALT)?MOD_ALT:0)|
        ((flags&HOTKEYF_CONTROL)?MOD_CONTROL:0)|((flags&HOTKEYF_SHIFT)?MOD_SHIFT:0),LOBYTE(key));
}
static void selectWeapon(int weapon,BOOL announce){
    if(weapon<0 || weapon>=WEAPON_COUNT)return;
    guideAdvance();s.weapon=weapon;recoil.age=0;guideTime=GetTickCount64();
    SendDlgItemMessageW(panel,145,CB_SETCURSEL,weapon,0);guideDraw();
    if(announce && notice){
        SetWindowTextW(notice,weaponNames[weapon]);
        int x=monitor.left+(monitor.right-monitor.left)/2-90;
        int y=monitor.top+(monitor.bottom-monitor.top)/2+70;
        SetWindowPos(notice,HWND_TOPMOST,x,y,180,28,SWP_NOACTIVATE|SWP_SHOWWINDOW);
        if(!SetTimer(panel,3,2000,NULL))ShowWindow(notice,SW_HIDE);
    }
    save();
}
static void preview(DRAWITEMSTRUCT *di,const Settings *v){
        int w=di->rcItem.right,h=di->rcItem.bottom;
        BITMAPINFO info={0};info.bmiHeader.biSize=sizeof(BITMAPINFOHEADER);
        info.bmiHeader.biWidth=w;info.bmiHeader.biHeight=-h;info.bmiHeader.biPlanes=1;info.bmiHeader.biBitCount=32;
        HDC dc=CreateCompatibleDC(di->hDC);DWORD *pixels=NULL;
        HBITMAP bmp=CreateDIBSection(dc,&info,DIB_RGB_COLORS,(void**)&pixels,NULL,0);
        if(!bmp){DeleteDC(dc);return;}
        HGDIOBJ old=SelectObject(dc,bmp);
        for(int y=0;y<h;y++)for(int x=0;x<w;x++){
            double d=distanceToInk(v,x+.5-w*.5,y+.5-h*.5);
            int bg=x<w/2?44:225;
            double f=fmin(1,fmax(0,.5-d))*v->opacity/100.;
            double a=fmin(1,fmax(0,.5+v->outline-d))*v->opacity/100.;
            double e=a-f;
            pixels[y*w+x]=RGB(bg*(1-a)+GetBValue(v->fill)*f+GetBValue(v->edge)*e,
                bg*(1-a)+GetGValue(v->fill)*f+GetGValue(v->edge)*e,bg*(1-a)+GetRValue(v->fill)*f+GetRValue(v->edge)*e);
        }
        BitBlt(di->hDC,0,0,w,h,dc,0,0,SRCCOPY);SelectObject(dc,old);DeleteObject(bmp);DeleteDC(dc);
    }

#include "interface.h"
static void syncUI(void){
    syncing=TRUE;
    CheckDlgButton(panel,131,s.dot);EnableWindow(GetDlgItem(panel,131),s.shape!=3);
    SendDlgItemMessageW(panel,130,CB_SETCURSEL,s.theme,0);applyTheme();
    int values[]={s.size,s.stroke,s.gap,s.opacity};
    for(int i=0;i<4;i++)SetDlgItemInt(panel,102+i,values[i],FALSE);
    SetDlgItemInt(panel,110,s.dx,TRUE);SetDlgItemInt(panel,111,s.dy,TRUE);
    CheckDlgButton(panel,107,s.outline);CheckDlgButton(panel,113,s.visible);
    SendDlgItemMessageW(panel,112,HKM_SETHOTKEY,s.key,0);
    SendDlgItemMessageW(panel,137,HKM_SETHOTKEY,s.guideKey,0);
    SendDlgItemMessageW(panel,146,HKM_SETHOTKEY,s.cycleKey,0);
    SendDlgItemMessageW(panel,147,HKM_SETHOTKEY,s.previousKey,0);
    SendDlgItemMessageW(panel,145,CB_SETCURSEL,s.weapon,0);
    CheckDlgButton(panel,136,guideEnabled);
    HWND keys=GetDlgItem(panel,138);
    for(int i=0;i<(int)SendMessageW(keys,CB_GETCOUNT,0,0);i++)
        if((int)SendMessageW(keys,CB_GETITEMDATA,i,0)==s.crouchKey)SendMessageW(keys,CB_SETCURSEL,i,0);
    SendDlgItemMessageW(panel,139,CB_SETCURSEL,s.crouchToggle,0);
    EnableWindow(GetDlgItem(panel,104),s.shape!=2 && s.shape!=3);
    displays();syncing=FALSE;draw();
}
static void toggle(void){s.visible=!s.visible;CheckDlgButton(panel,113,s.visible);draw();save();}
static void showPanel(void){ShowWindow(panel,SW_RESTORE);SetForegroundWindow(panel);}
static INT_PTR CALLBACK dialog(HWND hwnd,UINT msg,WPARAM wp,LPARAM lp){
    if(msg==WM_INITDIALOG){
        panel=hwnd;
        const WCHAR *themes[]={L"System",L"Light",L"Dark"};
        for(int i=0;i<3;i++)SendDlgItemMessageW(hwnd,130,CB_ADDSTRING,0,(LPARAM)themes[i]);
        for(int i=0;i<WEAPON_COUNT;i++)SendDlgItemMessageW(hwnd,145,CB_ADDSTRING,0,(LPARAM)weaponNames[i]);
        const WCHAR *modNames[]={L"Left Shift",L"Right Shift",L"Left Ctrl",L"Right Ctrl",L"Left Alt",L"Right Alt"};
        HWND keys=GetDlgItem(hwnd,138);
        for(int i=0;i<6;i++){int n=(int)SendMessageW(keys,CB_ADDSTRING,0,(LPARAM)modNames[i]);SendMessageW(keys,CB_SETITEMDATA,n,VK_LSHIFT+i);}
        for(int key='0';key<='Z';key++)if(key<='9' || key>='A'){
            WCHAR label[2]={(WCHAR)key,0};int n=(int)SendMessageW(keys,CB_ADDSTRING,0,(LPARAM)label);SendMessageW(keys,CB_SETITEMDATA,n,key);
        }
        SendDlgItemMessageW(hwnd,139,CB_ADDSTRING,0,(LPARAM)L"Hold");
        SendDlgItemMessageW(hwnd,139,CB_ADDSTRING,0,(LPARAM)L"Toggle");
        layout();
        tray.hWnd=hwnd;tray.uID=1;tray.uFlags=NIF_MESSAGE|NIF_ICON|NIF_TIP;
        tray.uCallbackMessage=WM_APP+1;tray.hIcon=LoadIconW(instance,MAKEINTRESOURCEW(1));
        SendMessageW(hwnd,WM_SETICON,ICON_BIG,(LPARAM)tray.hIcon);
        SendMessageW(hwnd,WM_SETICON,ICON_SMALL,(LPARAM)tray.hIcon);
        wcscpy(tray.szTip,L"Kausshair");Shell_NotifyIconW(NIM_ADD,&tray);
        syncUI();
        crouchUpdate(FALSE);
        if(!bindKey(1,s.key))SetDlgItemTextW(hwnd,121,L"Crosshair shortcut in use. Choose another key.");
        if(!bindKey(2,s.guideKey))SetDlgItemTextW(hwnd,121,L"Guide shortcut in use. Choose another key.");
        if(!bindKey(3,s.cycleKey))SetDlgItemTextW(hwnd,121,L"Gun shortcut in use. Choose another key.");
        if(!bindKey(4,s.previousKey))SetDlgItemTextW(hwnd,121,L"Previous gun shortcut in use. Choose another key.");
        return TRUE;
    }
    if(msg==taskbar){Shell_NotifyIconW(NIM_ADD,&tray);return TRUE;}
    if(msg==WM_DISPLAYCHANGE){guideReset();displays();draw();return TRUE;}
    if(msg==WM_HOTKEY){if(wp==1)toggle();else if(wp==2)guideEnable(!guideEnabled);else if(wp==3)selectWeapon((s.weapon+1)%WEAPON_COUNT,TRUE);else if(wp==4)selectWeapon((s.weapon+WEAPON_COUNT-1)%WEAPON_COUNT,TRUE);return TRUE;}
    if(msg==WM_TIMER && wp==3){KillTimer(panel,3);if(notice)ShowWindow(notice,SW_HIDE);return TRUE;}
    if(msg==WM_TIMER && wp==2 && guideEnabled){
        BOOL down=(GetAsyncKeyState(s.crouchKey)&0x8000)!=0;
        if(down!=crouchDown)crouchUpdate(down);
        guideAdvance();guideDraw();return TRUE;
    }
    if(msg==WM_INPUT && guideEnabled){
        RAWINPUT raw;UINT size=sizeof(raw);
        if(GetRawInputData((HRAWINPUT)lp,RID_INPUT,&raw,&size,sizeof(RAWINPUTHEADER))!=(UINT)-1 && raw.header.dwType==RIM_TYPEMOUSE){
            guideInput(&raw.data.mouse);
        }else guideReset();
        return FALSE;
    }
    if(msg==WM_INPUT_DEVICE_CHANGE && wp==GIDC_REMOVAL){guideReset();return TRUE;}
    if(msg==WM_APP+1){
        if(lp==WM_LBUTTONDBLCLK)showPanel();
        if(lp==WM_RBUTTONUP){
            POINT p;GetCursorPos(&p);HMENU menu=CreatePopupMenu();
            AppendMenuW(menu,0,1,L"Settings");AppendMenuW(menu,0,2,s.visible?L"Hide crosshair":L"Show crosshair");
            AppendMenuW(menu,0,4,guideEnabled?L"Disable spray guide":L"Enable spray guide");
            AppendMenuW(menu,0,3,L"Quit");SetForegroundWindow(hwnd);
            int item=TrackPopupMenu(menu,TPM_RETURNCMD|TPM_RIGHTBUTTON,p.x,p.y,0,hwnd,NULL);
            DestroyMenu(menu);if(item==1)showPanel();if(item==2)toggle();if(item==4)guideEnable(!guideEnabled);if(item==3)DestroyWindow(hwnd);
        }
        return TRUE;
    }
    if(msg==WM_DRAWITEM){
        if(wp==120)preview((DRAWITEMSTRUCT*)lp,&s);else paintButton((DRAWITEMSTRUCT*)lp);
        return TRUE;
    }
    if(msg==WM_CTLCOLORSTATIC || msg==WM_CTLCOLORDLG || msg==WM_CTLCOLOREDIT || msg==WM_CTLCOLORLISTBOX || msg==WM_CTLCOLORBTN)return background((HDC)wp);
    if(msg==WM_SETTINGCHANGE && !s.theme){applyTheme();return TRUE;}
    if(msg==WM_COMMAND && !syncing){
        int id=LOWORD(wp),event=HIWORD(wp);
        if(id==116 || id==IDCANCEL){DestroyWindow(hwnd);return TRUE;}
        if(id==115){ShowWindow(hwnd,SW_HIDE);return TRUE;}
        if(id==114){guideEnable(FALSE);UnregisterHotKey(hwnd,1);UnregisterHotKey(hwnd,2);UnregisterHotKey(hwnd,3);UnregisterHotKey(hwnd,4);s=defaults;syncUI();save();
            if(!bindKey(1,s.key))SetDlgItemTextW(hwnd,121,L"Crosshair shortcut in use. Choose another key.");
            if(!bindKey(2,s.guideKey))SetDlgItemTextW(hwnd,121,L"Guide shortcut in use. Choose another key.");
            if(!bindKey(3,s.cycleKey))SetDlgItemTextW(hwnd,121,L"Gun shortcut in use. Choose another key.");
            if(!bindKey(4,s.previousKey))SetDlgItemTextW(hwnd,121,L"Previous gun shortcut in use. Choose another key.");return TRUE;}
        if(id>=140 && id<=144){s.shape=id-140;syncUI();}
        else if(id==131)s.dot=IsDlgButtonChecked(hwnd,id);
        else if(id==130 && event==CBN_SELCHANGE){s.theme=(int)SendMessageW((HWND)lp,CB_GETCURSEL,0,0);applyTheme();}
        else if(id==132){exportCode();return TRUE;}
        else if(id==133){if(DialogBoxParamW(instance,MAKEINTRESOURCEW(2),hwnd,importDialog,0)!=IDOK)return TRUE;syncUI();}
        else if(id==134){advanced=!advanced;layout();return TRUE;}
        else if(id==135){ShellExecuteW(hwnd,L"open",L"https://github.com/kauie",NULL,NULL,SW_SHOWNORMAL);return TRUE;}
        else if(id==136){guideEnable(IsDlgButtonChecked(hwnd,id));return TRUE;}
        else if(id==145 && event==CBN_SELCHANGE){selectWeapon((int)SendMessageW((HWND)lp,CB_GETCURSEL,0,0),TRUE);return TRUE;}
        else if((id==138 || id==139) && event==CBN_SELCHANGE){
            int selected=(int)SendMessageW((HWND)lp,CB_GETCURSEL,0,0);
            if(selected==CB_ERR)return TRUE;
            if(id==138)s.crouchKey=(int)SendMessageW((HWND)lp,CB_GETITEMDATA,selected,0);else s.crouchToggle=selected;
            crouched=FALSE;crouchDown=FALSE;crouchUpdate(FALSE);
        }
        else if(id==109 && event==CBN_SELCHANGE){
            GetWindowTextW((HWND)lp,s.display,CCHDEVICENAME);displays();
        }else if(id==107 || id==113){
            if(id==107)s.outline=IsDlgButtonChecked(hwnd,id);else s.visible=IsDlgButtonChecked(hwnd,id);
        }else if(id==106 || id==108){
            COLORREF *color=id==106?&s.fill:&s.edge;
            CHOOSECOLORW c={sizeof(c)};c.hwndOwner=hwnd;c.rgbResult=*color;c.lpCustColors=palette;c.Flags=CC_RGBINIT|CC_FULLOPEN;
            if(!ChooseColorW(&c))return TRUE;*color=c.rgbResult;
        }else if((id==112 || id==137 || id==146 || id==147) && event==EN_CHANGE){
            int k=(int)SendMessageW((HWND)lp,HKM_GETHOTKEY,0,0);
            int hotkey=id==112?1:(id==137?2:(id==146?3:4));
            int *current=id==112?&s.key:(id==137?&s.guideKey:(id==146?&s.cycleKey:&s.previousKey));
            UnregisterHotKey(hwnd,hotkey);
            if(!bindKey(hotkey,k)){bindKey(hotkey,*current);syncing=TRUE;SendMessageW((HWND)lp,HKM_SETHOTKEY,*current,0);syncing=FALSE;
                SetDlgItemTextW(hwnd,121,L"Shortcut in use. Choose another toggle key.");return TRUE;}
            *current=k;
        }else if(((id>=102 && id<=105)||id==110||id==111) && (event==EN_CHANGE||event==EN_KILLFOCUS)){
            int *fields[]={&s.size,&s.stroke,&s.gap,&s.opacity,&s.dx,&s.dy};
            int lo[]={2,1,0,1,-8192,-8192},hi[]={128,32,126,100,8192,8192};
            int i=id<=105?id-102:id-106;
            WCHAR buf[64],*end;GetDlgItemTextW(hwnd,id,buf,64);long v=wcstol(buf,&end,10);
            if(end==buf || *end || v<lo[i] || v>hi[i]){
                if(event==EN_KILLFOCUS){syncing=TRUE;SetDlgItemInt(hwnd,id,*fields[i],TRUE);syncing=FALSE;}
                return TRUE;
            }
            if(*fields[i]==v)return TRUE;*fields[i]=v;
        }else return FALSE;
        draw();save();return TRUE;
    }
    if(msg==WM_CLOSE){DestroyWindow(hwnd);return TRUE;}
    if(msg==WM_DESTROY){guideEnable(FALSE);UnregisterHotKey(hwnd,1);UnregisterHotKey(hwnd,2);UnregisterHotKey(hwnd,3);UnregisterHotKey(hwnd,4);
        if(marker)DestroyWindow(marker);if(notice)DestroyWindow(notice);Shell_NotifyIconW(NIM_DELETE,&tray);PostQuitMessage(0);return TRUE;}
    return FALSE;
}
int WINAPI wWinMain(HINSTANCE inst,HINSTANCE prev,PWSTR cmd,int show){
    HANDLE lock=CreateMutexW(NULL,FALSE,L"Local\\Kausshair.Crosshair.1");
    if(GetLastError()==ERROR_ALREADY_EXISTS){
        HWND other=FindWindowW(L"#32770",L"Kausshair");if(other){ShowWindow(other,SW_RESTORE);SetForegroundWindow(other);}return 0;
    }
    instance=inst;SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    INITCOMMONCONTROLSEX cc={sizeof(cc),ICC_HOTKEY_CLASS};InitCommonControlsEx(&cc);
    load();taskbar=RegisterWindowMessageW(L"TaskbarCreated");
    WNDCLASSW wc={0};wc.hInstance=inst;wc.lpfnWndProc=DefWindowProcW;wc.lpszClassName=L"KausshairOverlay";
    RegisterClassW(&wc);
    overlay=CreateWindowExW(WS_EX_LAYERED|WS_EX_TRANSPARENT|WS_EX_NOACTIVATE|WS_EX_TOOLWINDOW|WS_EX_TOPMOST,
        wc.lpszClassName,L"",WS_POPUP,0,0,1,1,NULL,NULL,inst,NULL);
    marker=CreateWindowExW(WS_EX_LAYERED|WS_EX_TRANSPARENT|WS_EX_NOACTIVATE|WS_EX_TOOLWINDOW|WS_EX_TOPMOST,
        wc.lpszClassName,L"",WS_POPUP,0,0,1,1,NULL,NULL,inst,NULL);
    notice=CreateWindowExW(WS_EX_LAYERED|WS_EX_TRANSPARENT|WS_EX_NOACTIVATE|WS_EX_TOOLWINDOW|WS_EX_TOPMOST,
        L"STATIC",L"",WS_POPUP|SS_CENTER|SS_CENTERIMAGE,0,0,180,28,NULL,NULL,inst,NULL);
    if(!overlay || !marker || !notice)return 1;
    SetLayeredWindowAttributes(notice,0,230,LWA_ALPHA);
    SendMessageW(notice,WM_SETFONT,(WPARAM)GetStockObject(DEFAULT_GUI_FONT),TRUE);
    if(!makeMarker())return 1;
    if(!CreateDialogParamW(inst,MAKEINTRESOURCEW(1),NULL,dialog,0))return 1;
    ShowWindow(panel,SW_SHOW);
    MSG m;while(GetMessageW(&m,NULL,0,0)>0){if(!IsDialogMessageW(panel,&m)){TranslateMessage(&m);DispatchMessageW(&m);}}
    CloseHandle(lock);return 0;
}
