static BOOL advanced,dark;
static HBRUSH surface;
static COLORREF paper,ink;

static void layout(void){
    const int ids[]={103,104,105,107,108,109,110,111,112,114,137,138,139,146,147,210,211,212,213,214,215,216,218,221,222,223,224,225};
    for(unsigned i=0;i<sizeof(ids)/sizeof(ids[0]);i++)
        ShowWindow(GetDlgItem(panel,ids[i]),advanced?SW_SHOW:SW_HIDE);
    SetDlgItemTextW(panel,134,advanced?L"Less options":L"Advanced...");
    RECT units={0,0,320,advanced?460:265},outer,client;
    MapDialogRect(panel,&units);GetWindowRect(panel,&outer);GetClientRect(panel,&client);
    SetWindowPos(panel,NULL,0,0,outer.right-outer.left,
        units.bottom+outer.bottom-outer.top-client.bottom,SWP_NOMOVE|SWP_NOZORDER|SWP_NOACTIVATE);
}
static void applyTheme(void){
    DWORD light=1,bytes=sizeof(light);
    RegGetValueW(HKEY_CURRENT_USER,L"Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",
        L"AppsUseLightTheme",RRF_RT_REG_DWORD,NULL,&light,&bytes);
    dark=s.theme==2 || (s.theme==0 && !light);
    paper=dark?RGB(29,29,34):RGB(249,248,246);
    ink=dark?RGB(245,243,240):RGB(36,34,40);
    if(surface)DeleteObject(surface);
    surface=CreateSolidBrush(paper);
    DwmSetWindowAttribute(panel,20,&dark,sizeof(dark));
    RedrawWindow(panel,NULL,NULL,RDW_INVALIDATE|RDW_ERASE|RDW_ALLCHILDREN);
}
static INT_PTR background(HDC dc){
    SetTextColor(dc,ink);SetBkColor(dc,paper);
    return (INT_PTR)surface;
}
static void paintButton(DRAWITEMSTRUCT *d){
    int id=d->CtlID;
    BOOL selected=id>=140 && id<=144 && id-140==s.shape;
    COLORREF face=selected?RGB(98,69,128):(dark?RGB(53,51,60):RGB(231,228,234));
    if(d->itemState & ODS_SELECTED)face=RGB(112,93,128);
    RECT r=d->rcItem;
    HBRUSH brush=CreateSolidBrush(face);FillRect(d->hDC,&r,brush);DeleteObject(brush);
    WCHAR label[64];GetWindowTextW(d->hwndItem,label,64);
    SetBkMode(d->hDC,TRANSPARENT);SetTextColor(d->hDC,selected?RGB(255,255,255):ink);
    DrawTextW(d->hDC,label,-1,&r,DT_SINGLELINE|DT_CENTER|DT_VCENTER);
    if(d->itemState&ODS_FOCUS){InflateRect(&r,-2,-2);DrawFocusRect(d->hDC,&r);}
}
// The fixed-width v1 format stores six appearance bytes and two 24-bit colors.
static void exportCode(void){
    WCHAR code[64];
    swprintf(code,64,L"KAU1-%02X%02X%02X%02X%02X%02X-%06X%06X",
        s.shape,s.size,s.stroke,s.gap,s.opacity,s.outline|(s.dot<<1),(unsigned)s.fill,(unsigned)s.edge);
    BOOL copied=FALSE;
    if(OpenClipboard(panel)){
        SIZE_T bytes=(wcslen(code)+1)*sizeof(WCHAR);
        HGLOBAL mem=GlobalAlloc(GMEM_MOVEABLE,bytes);
        if(mem){
            void *dest=GlobalLock(mem);
            if(dest){
                memcpy(dest,code,bytes);GlobalUnlock(mem);
                copied=EmptyClipboard() && SetClipboardData(CF_UNICODETEXT,mem)!=NULL;
            }
            if(!copied)GlobalFree(mem);
        }
        CloseClipboard();
    }
    SetDlgItemTextW(panel,121,copied?L"Code copied. Paste it into a message to share.":L"Clipboard busy. Try exporting again.");
}
static int hexField(const WCHAR *p,int count){
    int result=0;
    while(count--){
        WCHAR c=*p++;
        if(c>=L'0' && c<=L'9')result=result*16+c-L'0';
        else if(c>=L'A' && c<=L'F')result=result*16+c-L'A'+10;
        else if(c>=L'a' && c<=L'f')result=result*16+c-L'a'+10;
        else return -1;
    }
    return result;
}
static BOOL decode(const WCHAR *code,Settings *v){
    if(wcslen(code)!=30 || wcsncmp(code,L"KAU1-",5) || code[17]!=L'-')return FALSE;
    int a[6];
    for(int i=0;i<6;i++){a[i]=hexField(code+5+i*2,2);if(a[i]<0)return FALSE;}
    int fill=hexField(code+18,6),edge=hexField(code+24,6);
    if(a[0]>4 || a[1]<2 || a[1]>128 || a[2]<1 || a[2]>32 || a[3]>126 ||
       a[4]<1 || a[4]>100 || a[5]>3 || fill<0 || edge<0)return FALSE;
    *v=s;
    v->shape=a[0];v->size=a[1];v->stroke=a[2];v->gap=a[3];v->opacity=a[4];
    v->outline=a[5]&1;v->dot=a[5]>>1;v->fill=fill;v->edge=edge;
    return TRUE;
}
static INT_PTR CALLBACK importDialog(HWND h,UINT m,WPARAM w,LPARAM l){
    static Settings candidate;
    static BOOL valid;
    if(m==WM_INITDIALOG){
        valid=FALSE;candidate=s;EnableWindow(GetDlgItem(h,IDOK),FALSE);
        DwmSetWindowAttribute(h,20,&dark,sizeof(dark));return TRUE;
    }
    if(m==WM_CTLCOLORSTATIC || m==WM_CTLCOLOREDIT || m==WM_CTLCOLORDLG)return background((HDC)w);
    if(m==WM_DRAWITEM && w==120){preview((DRAWITEMSTRUCT*)l,valid?&candidate:&s);return TRUE;}
    if(m==WM_COMMAND){
        if(LOWORD(w)==150 && HIWORD(w)==EN_CHANGE){
            WCHAR text[128];GetDlgItemTextW(h,150,text,128);
            valid=decode(text,&candidate);
            SetDlgItemTextW(h,151,valid?L"Ready to apply.":L"Paste the complete KAU1 code.");
            EnableWindow(GetDlgItem(h,IDOK),valid);InvalidateRect(GetDlgItem(h,120),NULL,FALSE);return TRUE;
        }
        if(LOWORD(w)==IDOK){
            if(!valid)return TRUE;
            s.shape=candidate.shape;s.size=candidate.size;s.stroke=candidate.stroke;s.gap=candidate.gap;
            s.opacity=candidate.opacity;s.outline=candidate.outline;s.dot=candidate.dot;
            s.fill=candidate.fill;s.edge=candidate.edge;
            EndDialog(h,IDOK);return TRUE;
        }
        if(LOWORD(w)==IDCANCEL){EndDialog(h,IDCANCEL);return TRUE;}
    }
    return FALSE;
}
