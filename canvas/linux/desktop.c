// Native desktop surface and event bridge for Linux.
#include <gtk/gtk.h>
#include <SDL.h>
#include <stdint.h>
#include <math.h>

typedef intptr_t H;
typedef uint16_t W;
typedef uint32_t U;
typedef struct { int x,y; } Pt;
typedef struct { int l,t,r,b; } Rect;
static char *utf(const W *s) {
    char *p = s ? g_utf16_to_utf8(s,-1,NULL,NULL,NULL) : NULL;
    return p ? p : g_strdup("");
}
static size_t store(W *dst, size_t cap, const char *s) {
    glong n = 0;
    g_autofree W *text = g_utf8_to_utf16(s,-1,NULL,&n,NULL);
    if (!text || n < 0 || (size_t)n >= cap) return 0;
    memcpy(dst,text,(n+1)*sizeof(W));
    return n;
}
U renart_audio(int input, int rate) {
    static gsize ready;
    if (g_once_init_enter(&ready)) {
        gboolean ok=SDL_InitSubSystem(SDL_INIT_AUDIO)==0;
        g_once_init_leave(&ready,ok?1:2);
    }
    if (ready!=1) return 0;
    SDL_AudioSpec fmt = {.freq=rate,.format=AUDIO_S16SYS,.channels=input?1:2,.samples=512};
    U id = SDL_OpenAudioDevice(NULL,input,&fmt,NULL,0);
    if (id) SDL_PauseAudioDevice(id,0);
    return id;
}

// One Cairo image surface per Rust Surface. Cairo's RGB24 uses native 0x00RRGGBB
// words and intentionally ignores the unused high byte written by CPU filters.
typedef struct {
    cairo_surface_t *surface;
    cairo_t *cr;
    H pen, font;
    int x,y,depth;
    U color,align;
} DC;
typedef struct { int kind,width; U color; PangoFontDescription *face; gboolean symbols; } Object;
static void source(cairo_t *cr,U c) {
    cairo_set_source_rgb(cr,(c&255)/255.,((c>>8)&255)/255.,((c>>16)&255)/255.);
}
H CreateCompatibleDC(H parent) { return (H)g_new0(DC,1); }
H CreateDIBSection(DC *dc,const int *info,U flags,U **out,H section,U offset) {
    dc->surface=cairo_image_surface_create(CAIRO_FORMAT_RGB24,info[1],-info[2]);
    if (cairo_surface_status(dc->surface)) return 0;
    dc->cr=cairo_create(dc->surface);
    *out=(U*)cairo_image_surface_get_data(dc->surface);
    return 1;
}
int DeleteDC(DC *dc) {
    if (dc->cr) cairo_destroy(dc->cr);
    if (dc->surface) cairo_surface_destroy(dc->surface);
    g_free(dc);
    return 1;
}
int GdiFlush(void) { return 1; }
H CreateSolidBrush(U c) {
    Object *obj=g_new0(Object,1);
    obj->color=c;
    return (H)obj;
}
H CreatePen(int style,int w,U c) {
    Object *p=(Object*)CreateSolidBrush(c);
    p->kind=2;
    p->width=MAX(w,1);
    return (H)p;
}
H CreateFontW(int h,int w,int esc,int ori,int weight,U italic,U under,U strike,U chars,
              U output,U clip,U quality,U family,const W *name) {
    g_autofree char *n=utf(name);
    Object *f=g_new0(Object,1);
    f->kind=3;
    f->symbols=strstr(n,"MDL2")!=NULL;
    const char *face="Liberation Sans";
    if (strstr(n,"Georgia") || strstr(n,"Times")) face="Liberation Serif";
    else if (strstr(n,"Consolas") || strstr(n,"Courier")) face="Liberation Mono";
    else if (strstr(n,"Impact") || strstr(n,"Black")) { face="DejaVu Sans"; weight=800; }
    else if (f->symbols) face="DejaVu Sans";
    f->face=pango_font_description_new();
    pango_font_description_set_family(f->face,face);
    pango_font_description_set_absolute_size(f->face,MAX(abs(h),1)*PANGO_SCALE);
    pango_font_description_set_weight(f->face,weight);
    if (italic) pango_font_description_set_style(f->face,PANGO_STYLE_ITALIC);
    return (H)f;
}
H SelectObject(DC *dc,H obj) {
    if (obj<=1) return 1;
    int kind=obj<=3?(int)obj:((Object*)obj)->kind;
    H *slot=kind==2?&dc->pen:&dc->font;
    H old=*slot;
    *slot=obj<=3?0:obj;
    return old?old:kind;
}
int DeleteObject(H h) {
    if (h>3) {
        Object *o=(Object*)h;
        if (o->face) pango_font_description_free(o->face);
        g_free(o);
    }
    return 1;
}
int SaveDC(DC *dc) { cairo_save(dc->cr); return ++dc->depth; }
int RestoreDC(DC *dc,int i) {
    if(i<0) i=dc->depth+i+1;
    if(i<1 || i>dc->depth) return 0;
    while(dc->depth>=i) { cairo_restore(dc->cr); dc->depth--; }
    return 1;
}
int IntersectClipRect(DC *dc,int l,int t,int r,int b) {
    cairo_rectangle(dc->cr,l,t,MAX(0,r-l),MAX(0,b-t));
    cairo_clip(dc->cr);
    return 1;
}
int FillRect(DC *dc,const Rect *r,const Object *b) {
    if(r->r>r->l && r->b>r->t) {
        source(dc->cr,b->color);
        cairo_rectangle(dc->cr,r->l,r->t,r->r-r->l,r->b-r->t);
        cairo_fill(dc->cr);
    }
    return 1;
}
int MoveToEx(DC *dc,int x,int y,Pt *prev) {
    if(prev) *prev=(Pt){dc->x,dc->y};
    dc->x=x; dc->y=y;
    return 1;
}
static double pen(DC *dc) {
    Object *p=(Object*)dc->pen;
    int w=p?p->width:1;
    source(dc->cr,p?p->color:0);
    cairo_set_line_width(dc->cr,w);
    return (w&1)?.5:0;
}
int LineTo(DC *dc,int x,int y) {
    double d=pen(dc);
    cairo_move_to(dc->cr,dc->x+d,dc->y+d);
    cairo_line_to(dc->cr,x+d,y+d);
    cairo_stroke(dc->cr);
    return MoveToEx(dc,x,y,NULL);
}
H GetStockObject(int id) { return 1; }
int Ellipse(DC *dc,int l,int t,int r,int b) {
    if(r<=l || b<=t) return 0;
    pen(dc);
    cairo_save(dc->cr);
    cairo_translate(dc->cr,(l+r)*.5,(b+t)*.5);
    cairo_scale(dc->cr,(r-l)*.5,(b-t)*.5);
    cairo_arc(dc->cr,0,0,1,0,G_PI*2);
    cairo_restore(dc->cr);
    cairo_stroke(dc->cr);
    return 1;
}
int RoundRect(DC *dc,int l,int t,int r,int b,int w,int h) {
    double k=MAX(0,MIN(MIN(w,h),MIN(r-l,b-t))*.5);
    pen(dc);
    cairo_arc(dc->cr,r-k,t+k,k,-G_PI/2,0);
    cairo_arc(dc->cr,r-k,b-k,k,0,G_PI/2);
    cairo_arc(dc->cr,l+k,b-k,k,G_PI/2,G_PI);
    cairo_arc(dc->cr,l+k,t+k,k,G_PI,1.5*G_PI);
    cairo_close_path(dc->cr);
    cairo_stroke(dc->cr);
    return 1;
}
int SetBkMode(DC *dc,int mode) { return 1; }
U SetTextColor(DC *dc,U c) { U old=dc->color; dc->color=c; return old; }
U SetTextAlign(DC *dc,U a) { U old=dc->align; dc->align=a; return old; }
static const char *symbol(W ch) {
    switch(ch) {
    case 0xe70d: return "⌄"; case 0xe70e: return "⌃"; case 0xe710: return "+";
    case 0xe7b3: case 0xe8b7: return "▱"; case 0xed1a: return "▣";
    case 0xe72e: return "▢"; case 0xe785: return "●"; case 0xe8c8: return "⧉";
    case 0xe74a: return "↑"; case 0xe74b: return "↓"; case 0xe74d: return "×";
    case 0xe8e5: return "▤"; case 0xe76c: return "›"; case 0xe80f: return "⌂";
    case 0xe7a7: return "↷"; case 0xe7a6: return "↶"; case 0xe738: return "☑";
    case 0xe8ab: return "⇧"; case 0xe897: return "◷"; case 0xe91b: return "◫";
    case 0xe7c1: return "◩"; case 0xe735: return "★"; case 0xe734: return "☆";
    case 0xe711: return "×"; case 0xe76b: return "‹"; case 0xe8b2: return "▦";
    case 0xe892: return "↤"; case 0xe769: return "Ⅱ"; case 0xe768: return "▶";
    case 0xe893: return "↦"; case 0xe74f: return "■"; case 0xe767: return "♪";
    case 0xe890: return "↶"; case 0xe895: return "⟳"; case 0xe7c9: return "◩";
    case 0xe71a: return "⚑"; case 0xe8ee: return "▥"; case 0xe712: return "⋯";
    default: return "•";
    }
}
static PangoLayout *layout(DC *dc,const W *s,int n) {
    PangoLayout *p=pango_cairo_create_layout(dc->cr);
    Object *f=(Object*)dc->font;
    if(f) pango_layout_set_font_description(p,f->face);
    g_autofree char *text=g_utf16_to_utf8(s,n,NULL,NULL,NULL);
    if(f && f->symbols && n!=0 && *s>=0xe000 && *s<=0xf8ff)
        pango_layout_set_text(p,symbol(*s),-1);
    else pango_layout_set_text(p,text?text:"",-1);
    return p;
}
int DrawTextW(DC *dc,const W *s,int n,Rect *r,U flags) {
    PangoLayout *p=layout(dc,s,n);
    int w,h,avail=r->r-r->l;
    if(flags&0x20) pango_layout_set_single_paragraph_mode(p,TRUE);
    pango_layout_get_pixel_size(p,&w,&h);
    if(flags&0x400) { r->r=r->l+w; r->b=r->t+h; }
    else if(avail>0 && r->b>r->t) {
        if((flags&0x8000) && w>avail) {
            pango_layout_set_width(p,avail*PANGO_SCALE);
            pango_layout_set_ellipsize(p,PANGO_ELLIPSIZE_END);
            w=avail;
        }
        int x=r->l+((flags&1)?(avail-w)/2:((flags&2)?avail-w:0));
        int y=r->t+((flags&4)?(r->b-r->t-h)/2:0);
        cairo_save(dc->cr);
        IntersectClipRect(dc,r->l,r->t,r->r,r->b);
        cairo_move_to(dc->cr,x,y);
        source(dc->cr,dc->color);
        pango_cairo_show_layout(dc->cr,p);
        cairo_new_path(dc->cr);
        cairo_restore(dc->cr);
    }
    g_object_unref(p);
    return h;
}
int GetTextExtentPoint32W(DC *dc,const W *s,int n,Pt *out) {
    PangoLayout *p=layout(dc,s,n);
    pango_layout_get_pixel_size(p,&out->x,&out->y);
    g_object_unref(p);
    return 1;
}
int ExtTextOutW(DC *dc,int x,int y,U opts,const Rect *clip,const W *s,U n,const int *dx) {
    cairo_save(dc->cr);
    if(clip && (opts&4)) IntersectClipRect(dc,clip->l,clip->t,clip->r,clip->b);
    source(dc->cr,dc->color);
    for(U i=0;i<n;) {
        U k=dx?((s[i]>=0xd800 && s[i]<=0xdbff && i+1<n)?2:1):n;
        PangoLayout *p=layout(dc,s+i,k);
        double baseline=(dc->align&24)?pango_layout_get_baseline(p)/(double)PANGO_SCALE:0;
        cairo_move_to(dc->cr,x,y-baseline);
        pango_cairo_show_layout(dc->cr,p);
        g_object_unref(p);
        if(dx) for(U j=0;j<k;j++) x+=dx[i+j];
        i+=k;
    }
    cairo_new_path(dc->cr);
    cairo_restore(dc->cr);
    return 1;
}

// GTK callbacks enqueue input. Only the outer Rust loop may mutate an editor.
// A worker can post a frame-ready notification without touching GTK.
typedef H (*WindowProc)(H,U,uintptr_t,H);
typedef struct { U style; WindowProc proc; } WindowClass;
typedef struct { H hwnd; U msg; uintptr_t wp; H lp; U time; Pt pt; U priv; } Msg;
static WindowProc dispatch;
static GtkWidget *window,*area,*layer;
static GAsyncQueue *queue;
static cairo_surface_t *front;
static gboolean quitting,painting;
static H capture;
static U mods;
static GdkPixbuf *badge;
static GHashTable *timers;
static gboolean pressed[256];
static GAsyncQueue *events(void) {
    static gsize ready;
    if(g_once_init_enter(&ready)) {
        queue=g_async_queue_new_full(g_free);
        g_once_init_leave(&ready,1);
    }
    return queue;
}
static void enqueue(H h,U msg,uintptr_t wp,H lp,U state) {
    Msg *m=g_new0(Msg,1);
    *m=(Msg){.hwnd=h,.msg=msg,.wp=wp,.lp=lp,.priv=state};
    g_async_queue_push(events(),m);
    g_main_context_wakeup(g_main_context_default());
}
int PostMessageW(H h,U msg,uintptr_t wp,H lp) {
    if(h) enqueue(h,msg,wp,lp,0);
    return 1;
}
int InvalidateRect(H h,const Rect *r,int erase) {
    if(h && !painting) { painting=TRUE; PostMessageW(h,15,0,0); }
    return 1;
}
int GetMessageW(Msg *out,H h,U min,U max) {
    while(!quitting) {
        Msg *m=g_async_queue_try_pop(events());
        if(m) {
            *out=*m;
            mods=m->priv;
            g_free(m);
            if(out->msg==15) painting=FALSE;
            return 1;
        }
        g_main_context_iteration(NULL,TRUE);
    }
    return 0;
}
int TranslateMessage(const Msg *m) { return 0; }
H DispatchMessageW(const Msg *m) {
    if(m->hwnd!=(H)window) return 0;
    return dispatch(m->hwnd,m->msg,m->wp,m->lp);
}
void PostQuitMessage(int status) { quitting=TRUE; g_main_context_wakeup(NULL); }
int DestroyWindow(H h) {
    if(!h) return 0;
    if(h==(H)window) {
        quitting=TRUE;
        if(front) { cairo_surface_destroy(front); front=NULL; }
        g_clear_object(&badge);
    }
    gtk_widget_destroy((GtkWidget*)h);
    return 1;
}
H DefWindowProcW(H h,U msg,uintptr_t wp,H lp) {
    if(msg==16) DestroyWindow(h);
    return 0;
}
static gboolean close_request(GtkWidget *widget,GdkEvent *e,gpointer data) {
    dispatch((H)widget,16,0,0);
    return TRUE;
}
static gboolean tick(gpointer data) {
    PostMessageW((H)window,0x113,(uintptr_t)data,0);
    return !quitting;
}
int KillTimer(H h,uintptr_t id) {
    if(!timers) return 0;
    guint src=GPOINTER_TO_UINT(g_hash_table_lookup(timers,(gpointer)id));
    if(src) { g_source_remove(src); g_hash_table_remove(timers,(gpointer)id); }
    return src!=0;
}
uintptr_t SetTimer(H h,uintptr_t id,U ms,H proc) {
    if(!timers) timers=g_hash_table_new(g_direct_hash,g_direct_equal);
    KillTimer(h,id);
    guint src=g_timeout_add(ms,tick,(gpointer)id);
    g_hash_table_insert(timers,(gpointer)id,GUINT_TO_POINTER(src));
    return src?id:0;
}
static gboolean draw(GtkWidget *widget,cairo_t *cr,gpointer data) {
    if(front) cairo_set_source_surface(cr,front,0,0);
    else cairo_set_source_rgb(cr,.12,.13,.14);
    cairo_paint(cr);
    return TRUE;
}
static void resize(GtkWidget *widget,GtkAllocation *a,gpointer data) {
    InvalidateRect((H)window,NULL,0);
}
int GetClientRect(H h,Rect *r) {
    *r=(Rect){0,0,gtk_widget_get_allocated_width(area),gtk_widget_get_allocated_height(area)};
    return 1;
}
H BeginPaint(H h,void *paint) { return h; }
int EndPaint(H h,const void *paint) { return 1; }
int BitBlt(H dst,int x,int y,int w,int h,DC *src,int sx,int sy,U rop) {
    if(dst!=(H)window || !area) return 0;
    cairo_surface_mark_dirty(src->surface);
    if(front) cairo_surface_destroy(front);
    front=cairo_surface_reference(src->surface);
    gtk_widget_queue_draw(area);
    return 1;
}
H GetModuleHandleW(const W *p) { return 1; }
int SetProcessDPIAware(void) { return gtk_init_check(NULL,NULL); }
int GetSystemMetrics(int n) {
    GdkDisplay *d=gdk_display_get_default();
    GdkMonitor *monitor=d?gdk_display_get_primary_monitor(d):NULL;
    if(!monitor && d) monitor=gdk_display_get_monitor(d,0);
    GdkRectangle r={0,0,1280,800};
    if(monitor) gdk_monitor_get_workarea(monitor,&r);
    return n?r.height:r.width;
}
W RegisterClassW(const WindowClass *c) {
    if(!gtk_init_check(NULL,NULL)) { g_printerr("RenART needs an X11 or Wayland display.\n"); return 0; }
    dispatch=c->proc;
    return 1;
}
H LoadCursorW(H i,const W *name) { return (H)name; }
H SetCursor(H id) {
    static H last;
    if(!area || last==id || !gtk_widget_get_window(area)) return last;
    const char *name=id==32649?"pointer":id==32515?"crosshair":id==32513?"text":
                     id==32644?"ew-resize":id==32645?"ns-resize":id==32646?"move":"default";
    GdkCursor *cursor=gdk_cursor_new_from_name(gtk_widget_get_display(area),name);
    gdk_window_set_cursor(gtk_widget_get_window(area),cursor);
    g_clear_object(&cursor);
    H old=last; last=id; return old;
}
H LoadIconW(H i,const W *name) { return 1; }
H LoadImageW(H i,const W *name,U kind,int w,int h,U flags) { return 1; }
int DrawIconEx(DC *dc,int x,int y,H icon,int w,int h,U step,H brush,U flags) {
    if(!badge || w<=0 || h<=0) return 0;
    cairo_save(dc->cr);
    cairo_translate(dc->cr,x,y);
    cairo_scale(dc->cr,(double)w/gdk_pixbuf_get_width(badge),(double)h/gdk_pixbuf_get_height(badge));
    gdk_cairo_set_source_pixbuf(dc->cr,badge,0,0);
    cairo_paint(dc->cr);
    cairo_restore(dc->cr);
    return 1;
}
static void load_badge(const char *title) {
    g_autofree char *exe=g_file_read_link("/proc/self/exe",NULL);
    if(!exe) return;
    g_autofree char *dir=g_path_get_dirname(exe);
    const char *app=g_str_has_prefix(title,"RenART ")?title+7:"Launcher";
    g_autofree char *name=g_strconcat(strcmp(app,"Launcher")?app:"RenART",".png",NULL);
    const char *folders[]={"icons","../../icons",NULL};
    for(int i=0;folders[i] && !badge;i++) {
        g_autofree char *file=g_build_filename(dir,folders[i],name,NULL);
        badge=gdk_pixbuf_new_from_file_at_scale(file,64,64,TRUE,NULL);
    }
    if(badge) gtk_window_set_icon(GTK_WINDOW(window),badge);
}
int ScreenToClient(H h,Pt *p) { return 1; }
int ClientToScreen(H h,Pt *p) { return 1; }
H GetCapture(void) { return capture; }
H SetCapture(H h) { H old=capture; capture=h; return old; }
int ReleaseCapture(void) { capture=0; return 1; }
int16_t GetKeyState(int k) {
    U mask=k==16?GDK_SHIFT_MASK:k==17?GDK_CONTROL_MASK:k==18?GDK_MOD1_MASK:k==1?GDK_BUTTON1_MASK:0;
    return (mods&mask)?INT16_MIN:0;
}
static H coords(double x,double y) { return (uint16_t)(int)x | ((U)(uint16_t)(int)y<<16); }
static U buttons(U s) {
    return ((s&GDK_BUTTON1_MASK)?1:0)|((s&GDK_SHIFT_MASK)?4:0)|((s&GDK_CONTROL_MASK)?8:0);
}
static gboolean mouse(GtkWidget *widget,GdkEventButton *e,gpointer data) {
    if(e->button!=1 && e->button!=2) return FALSE;
    gboolean up=e->type==GDK_BUTTON_RELEASE;
    U msg=e->button==2?(up?0x208:0x207):(up?0x202:e->type==GDK_2BUTTON_PRESS?0x203:0x201);
    U state=up?e->state&~GDK_BUTTON1_MASK:e->state|GDK_BUTTON1_MASK;
    enqueue((H)window,msg,buttons(state),coords(e->x,e->y),state);
    return TRUE;
}
static gboolean motion(GtkWidget *widget,GdkEventMotion *e,gpointer data) {
    enqueue((H)window,0x200,buttons(e->state),coords(e->x,e->y),e->state);
    return TRUE;
}
static gboolean wheel(GtkWidget *widget,GdkEventScroll *e,gpointer data) {
    double dy=e->direction==GDK_SCROLL_UP?1:e->direction==GDK_SCROLL_DOWN?-1:-e->delta_y;
    int delta=CLAMP(round(dy*120),-1200,1200);
    if(delta) enqueue((H)window,0x20a,buttons(e->state)|((U)(uint16_t)delta<<16),coords(e->x,e->y),e->state);
    return TRUE;
}
static U vk(U key) {
    if(key>=GDK_KEY_F1 && key<=GDK_KEY_F12) return 112+key-GDK_KEY_F1;
    if(key>=GDK_KEY_KP_0 && key<=GDK_KEY_KP_9) return 96+key-GDK_KEY_KP_0;
    switch(key) {
    case GDK_KEY_BackSpace:return 8;
    case GDK_KEY_Tab:case GDK_KEY_ISO_Left_Tab:return 9;
    case GDK_KEY_Return:case GDK_KEY_KP_Enter:return 13;
    case GDK_KEY_Escape:return 27;
    case GDK_KEY_Page_Up:return 33; case GDK_KEY_Page_Down:return 34;
    case GDK_KEY_End:return 35;case GDK_KEY_Home:return 36;
    case GDK_KEY_Left:return 37;case GDK_KEY_Up:return 38;
    case GDK_KEY_Right:return 39;case GDK_KEY_Down:return 40;
    case GDK_KEY_Insert:return 45;case GDK_KEY_Delete:return 46;
    case GDK_KEY_KP_Add:return 107;case GDK_KEY_KP_Subtract:return 109;
    case ';':return 186;case '=':case '+':return 187;case ',':case '<':return 188;
    case '-':case '_':return 189;case '.':case '>':return 190;case '/':return 191;
    case '`':return 192;case '[':case '{':return 219;case '\\':return 220;
    case ']':case '}':return 221;case '\'':return 222;
    default:return key<128?gdk_keyval_to_upper(key):0;
    }
}
static gboolean keyboard(GtkWidget *widget,GdkEventKey *e,gpointer data) {
    U k=vk(e->keyval);
    if(!k) return FALSE;
    if(e->type==GDK_KEY_RELEASE) { pressed[k]=FALSE; return FALSE; }
    GtkWidget *focus=gtk_window_get_focus(GTK_WINDOW(window));
    gboolean field=focus && (GTK_IS_ENTRY(focus)||GTK_IS_TEXT_VIEW(focus));
    if(field && k!=27 && k!=9 && !(k==13 && (!GTK_IS_TEXT_VIEW(focus)||(e->state&GDK_CONTROL_MASK)))) return FALSE;
    if(k==115 && (e->state&GDK_MOD1_MASK)) { gtk_window_close(GTK_WINDOW(window)); return TRUE; }
    enqueue((H)(field?focus:window),(e->state&GDK_MOD1_MASK)?0x104:0x100,k,pressed[k]?1<<30:0,e->state);
    pressed[k]=TRUE;
    return TRUE;
}
static gboolean unfocus(GtkWidget *widget,GdkEvent *e,gpointer data) {
    memset(pressed,0,sizeof pressed);
    if(capture) { capture=0; dispatch((H)window,0x215,0,0); }
    return FALSE;
}
H CreateWindowExW(U ex,const W *cls,const W *t,U style,int x,int y,int w,int h,H parent,H menu,H i,H p) {
    g_autofree char *title=utf(t);
    if(parent) {
        GtkWidget *edit;
        if(style&4) {
            edit=gtk_text_view_new();
            gtk_text_view_set_wrap_mode(GTK_TEXT_VIEW(edit),GTK_WRAP_WORD_CHAR);
            gtk_text_buffer_set_text(gtk_text_view_get_buffer(GTK_TEXT_VIEW(edit)),title,-1);
        } else {
            edit=gtk_entry_new();
            gtk_entry_set_width_chars(GTK_ENTRY(edit),1);
            gtk_entry_set_text(GTK_ENTRY(edit),title);
        }
        gtk_widget_set_size_request(edit,MAX(1,w),MAX(h,24));
        // Only the actual text field gets an input window. A full-size overlay
        // would swallow pointer events before they reach the editor surface.
        gtk_widget_set_halign(edit,GTK_ALIGN_START);
        gtk_widget_set_valign(edit,GTK_ALIGN_START);
        gtk_widget_set_margin_start(edit,MAX(x,0));
        gtk_widget_set_margin_top(edit,MAX(y,0));
        gtk_overlay_add_overlay(GTK_OVERLAY(layer),edit);
        gtk_widget_show(edit);
        gtk_widget_grab_focus(edit);
        return (H)edit;
    }
    if(!dispatch || !gdk_display_get_default()) return 0;
    window=gtk_window_new(GTK_WINDOW_TOPLEVEL);
    gtk_window_set_title(GTK_WINDOW(window),title);
    load_badge(title);
    Pt limits[5]={0};
    dispatch((H)window,0x24,0,(H)limits);
    gtk_window_set_default_size(GTK_WINDOW(window),w,h);
    gtk_widget_set_size_request(window,limits[3].x,limits[3].y);
    gtk_window_set_position(GTK_WINDOW(window),GTK_WIN_POS_CENTER);
    layer=gtk_overlay_new();
    gtk_container_add(GTK_CONTAINER(window),layer);
    area=gtk_drawing_area_new();
    gtk_widget_set_can_focus(area,TRUE);
    gtk_container_add(GTK_CONTAINER(layer),area);
    gtk_widget_add_events(area,GDK_BUTTON_PRESS_MASK|GDK_BUTTON_RELEASE_MASK|GDK_POINTER_MOTION_MASK|GDK_SCROLL_MASK|GDK_SMOOTH_SCROLL_MASK);
    g_signal_connect(area,"draw",G_CALLBACK(draw),NULL);
    g_signal_connect(area,"size-allocate",G_CALLBACK(resize),NULL);
    g_signal_connect(area,"motion-notify-event",G_CALLBACK(motion),NULL);
    g_signal_connect(area,"button-press-event",G_CALLBACK(mouse),NULL);
    g_signal_connect(area,"button-release-event",G_CALLBACK(mouse),NULL);
    g_signal_connect(area,"scroll-event",G_CALLBACK(wheel),NULL);
    g_signal_connect(window,"delete-event",G_CALLBACK(close_request),NULL);
    g_signal_connect(window,"key-press-event",G_CALLBACK(keyboard),NULL);
    g_signal_connect(window,"key-release-event",G_CALLBACK(keyboard),NULL);
    g_signal_connect(window,"focus-out-event",G_CALLBACK(unfocus),NULL);
    gtk_widget_show_all(window);
    if(style&0x01000000) gtk_window_maximize(GTK_WINDOW(window));
    gtk_widget_grab_focus(area);
    return (H)window;
}
H SetFocus(H h) { gtk_widget_grab_focus(h==(H)window?area:(GtkWidget*)h); return 0; }
int SetWindowTextW(H h,const W *t) {
    g_autofree char *s=utf(t);
    if(h && h==(H)window) gtk_window_set_title(GTK_WINDOW(window),s);
    else if(h && GTK_IS_ENTRY((GtkWidget*)h)) gtk_entry_set_text(GTK_ENTRY((GtkWidget*)h),s);
    return 1;
}
int GetWindowTextW(H h,W *out,int n) {
    GtkWidget *w=(GtkWidget*)h;
    if(!h || n<=0) return 0;
    if(GTK_IS_ENTRY(w)) return store(out,n,gtk_entry_get_text(GTK_ENTRY(w)));
    if(!GTK_IS_TEXT_VIEW(w)) return 0;
    GtkTextBuffer *b=gtk_text_view_get_buffer(GTK_TEXT_VIEW(w));
    GtkTextIter start,end;
    gtk_text_buffer_get_bounds(b,&start,&end);
    g_autofree char *text=gtk_text_buffer_get_text(b,&start,&end,TRUE);
    return store(out,n,text);
}
H SendMessageW(H h,U m,uintptr_t wp,H lp) {
    if(!h || h==(H)window) return 0;
    GtkWidget *w=(GtkWidget*)h;
    if(GTK_IS_ENTRY(w)) {
        if(m==0xc5) gtk_entry_set_max_length(GTK_ENTRY(w),MIN(wp,65535));
        if(m==0xb1) gtk_editable_select_region(GTK_EDITABLE(w),0,-1);
    } else if(m==0xb1 && GTK_IS_TEXT_VIEW(w)) {
        GtkTextBuffer *b=gtk_text_view_get_buffer(GTK_TEXT_VIEW(w));
        GtkTextIter start,end;
        gtk_text_buffer_get_bounds(b,&start,&end);
        gtk_text_buffer_select_range(b,&start,&end);
    }
    return 0;
}

// File chooser and clipboard requests are confined to the GTK thread.
typedef struct {
    U size; H owner,instance; const W *filter,*custom; U ncustom,index;
    W *file; U max; const W *filetitle; U mt; const W *dir,*title; U flags;
    W offset,ext; const W *suffix;
} Dialog;
typedef struct { U size; H owner,instance; U rgb; U *custom; U flags; } Color;
static int ask(const char *title,const char *body,U flags) {
    if(!window || quitting) { g_printerr("%s: %s\n",title,body); return 2; }
    int kind=flags&15;
    GtkWidget *d=gtk_message_dialog_new(GTK_WINDOW(window),GTK_DIALOG_MODAL,
        (flags&0xf0)==0x10?GTK_MESSAGE_ERROR:(kind?GTK_MESSAGE_QUESTION:GTK_MESSAGE_INFO),
        GTK_BUTTONS_NONE,"%s",body);
    gtk_window_set_title(GTK_WINDOW(d),title);
    if(kind==3 || kind==4) {
        if(kind==3) gtk_dialog_add_button(GTK_DIALOG(d),"_Cancel",2);
        gtk_dialog_add_buttons(GTK_DIALOG(d),"_No",7,"_Yes",6,NULL);
    } else {
        if(kind==1) gtk_dialog_add_button(GTK_DIALOG(d),"_Cancel",2);
        gtk_dialog_add_button(GTK_DIALOG(d),"_OK",1);
    }
    int answer=gtk_dialog_run(GTK_DIALOG(d));
    gtk_widget_destroy(d);
    return answer<0?2:answer;
}
int MessageBoxW(H h,const W *t,const W *caption,U flags) {
    g_autofree char *title=utf(caption),*body=utf(t);
    if(!h || !window) { g_printerr("%s: %s\n",title,body); return 2; }
    return ask(title,body,flags);
}
static const W *next(const W *p) { while(*p) p++; return p+1; }
static void filters(GtkFileChooser *chooser,const W *list) {
    for(const W *p=list;p && *p;) {
        g_autofree char *name=utf(p);
        p=next(p);
        g_autofree char *patterns=utf(p);
        p=next(p);
        GtkFileFilter *f=gtk_file_filter_new();
        gtk_file_filter_set_name(f,name);
        g_auto(GStrv) parts=g_strsplit(patterns,";",-1);
        for(int i=0;parts[i];i++) {
            g_autofree char *upper=g_ascii_strup(parts[i],-1);
            gtk_file_filter_add_pattern(f,strcmp(parts[i],"*.*")?parts[i]:"*");
            gtk_file_filter_add_pattern(f,upper);
        }
        gtk_file_chooser_add_filter(chooser,f);
    }
}
static gboolean choose(Dialog *d,gboolean save) {
    if(!window || d->max<2) return FALSE;
    GtkFileChooserNative *dialog=gtk_file_chooser_native_new(save?"Save As":"Open",
        GTK_WINDOW(window),save?GTK_FILE_CHOOSER_ACTION_SAVE:GTK_FILE_CHOOSER_ACTION_OPEN,NULL,NULL);
    GtkFileChooser *fc=GTK_FILE_CHOOSER(dialog);
    gtk_file_chooser_set_select_multiple(fc,!save && (d->flags&0x200));
    filters(fc,d->filter);
    GSList *paths=NULL;
    if(gtk_native_dialog_run(GTK_NATIVE_DIALOG(dialog))==GTK_RESPONSE_ACCEPT)
        paths=gtk_file_chooser_get_filenames(fc);
    g_object_unref(dialog);
    if(!paths) return FALSE;
    gboolean ok=FALSE;
    if(save) {
        g_autofree char *suffix=utf(d->suffix);
        g_autofree char *base=g_path_get_basename(paths->data);
        gboolean add=*suffix && strcmp(suffix,"frames") && !strrchr(base,'.');
        g_autofree char *path=add?g_strconcat(paths->data,".",suffix,NULL):g_strdup(paths->data);
        g_autofree char *prompt=g_strdup_printf("Replace the existing file “%s”?",path);
        if(!g_file_test(path,G_FILE_TEST_EXISTS) || ask("Confirm overwrite",prompt,4)==6)
            ok=store(d->file,d->max,path)>0;
    } else if(!paths->next) ok=store(d->file,d->max,paths->data)>0;
    else {
        g_autofree char *dir=g_path_get_dirname(paths->data);
        size_t used=store(d->file,d->max,dir)+1;
        ok=used>1;
        for(GSList *p=paths;ok && p;p=p->next) {
            // Absolute names also support selection across folders in a search.
            size_t n=store(d->file+used,d->max-used,p->data);
            ok=n>0 && used+n+1<d->max;
            used+=n+1;
        }
        if(ok) d->file[used]=0;
    }
    g_slist_free_full(paths,g_free);
    return ok;
}
int GetOpenFileNameW(Dialog *d) { return choose(d,FALSE); }
int GetSaveFileNameW(Dialog *d) { return choose(d,TRUE); }
size_t renart_folder(const W *label,W *buf,size_t size) {
    g_autofree char *title=utf(label);
    GtkFileChooserNative *d=gtk_file_chooser_native_new(title,GTK_WINDOW(window),
        GTK_FILE_CHOOSER_ACTION_SELECT_FOLDER,NULL,NULL);
    size_t n=0;
    if(gtk_native_dialog_run(GTK_NATIVE_DIALOG(d))==GTK_RESPONSE_ACCEPT) {
        g_autofree char *path=gtk_file_chooser_get_filename(GTK_FILE_CHOOSER(d));
        if(path) n=store(buf,size,path);
    }
    g_object_unref(d);
    return n;
}
int ChooseColorW(Color *c) {
    GtkWidget *d=gtk_color_chooser_dialog_new("Choose color",GTK_WINDOW(window));
    GdkRGBA value={(c->rgb&255)/255.,((c->rgb>>8)&255)/255.,((c->rgb>>16)&255)/255.,1};
    gtk_color_chooser_set_use_alpha(GTK_COLOR_CHOOSER(d),FALSE);
    gtk_color_chooser_set_rgba(GTK_COLOR_CHOOSER(d),&value);
    gboolean ok=gtk_dialog_run(GTK_DIALOG(d))==GTK_RESPONSE_OK;
    if(ok) {
        gtk_color_chooser_get_rgba(GTK_COLOR_CHOOSER(d),&value);
        c->rgb=(U)round(value.red*255)|((U)round(value.green*255)<<8)|((U)round(value.blue*255)<<16);
    }
    gtk_widget_destroy(d);
    return ok;
}
static void drop(GtkWidget *w,GdkDragContext *ctx,int x,int y,GtkSelectionData *selection,
                 U info,U time,gpointer data) {
    g_auto(GStrv) uris=gtk_selection_data_get_uris(selection);
    GPtrArray *paths=g_ptr_array_new_with_free_func(g_free);
    for(int i=0;uris && uris[i];i++) {
        char *path=g_filename_from_uri(uris[i],NULL,NULL);
        if(path) g_ptr_array_add(paths,path);
    }
    gtk_drag_finish(ctx,paths->len>0,FALSE,time);
    if(paths->len) PostMessageW((H)window,0x233,(uintptr_t)paths,0);
    else g_ptr_array_unref(paths);
}
void DragAcceptFiles(H h,int yes) {
    GtkWidget *w=(GtkWidget*)h;
    if(!yes) { gtk_drag_dest_unset(w); return; }
    gtk_drag_dest_set(w,GTK_DEST_DEFAULT_ALL,NULL,0,GDK_ACTION_COPY);
    gtk_drag_dest_add_uri_targets(w);
    g_signal_connect(w,"drag-data-received",G_CALLBACK(drop),NULL);
}
U DragQueryFileW(GPtrArray *paths,U i,W *buf,U n) {
    if(i==UINT32_MAX) return paths->len;
    if(i>=paths->len) return 0;
    const char *path=g_ptr_array_index(paths,i);
    if(buf) return store(buf,n,path);
    glong len=0;
    g_free(g_utf8_to_utf16(path,-1,NULL,&len,NULL));
    return len;
}
void DragFinish(GPtrArray *paths) { g_ptr_array_unref(paths); }

typedef struct { GtkWidget *menu; GMainLoop *loop; int selected; } Menu;
static void activate(GtkWidget *item,gpointer data) {
    Menu *m=data;
    m->selected=GPOINTER_TO_INT(g_object_get_data(G_OBJECT(item),"id"));
}
static void done(GtkWidget *widget,gpointer data) { g_main_loop_quit(((Menu*)data)->loop); }
H CreatePopupMenu(void) {
    Menu *m=g_new0(Menu,1);
    m->menu=g_object_ref_sink(gtk_menu_new());
    m->loop=g_main_loop_new(NULL,FALSE);
    g_signal_connect(m->menu,"selection-done",G_CALLBACK(done),m);
    return (H)m;
}
int AppendMenuW(Menu *m,U flags,uintptr_t id,const W *label) {
    g_autofree char *text=utf(label);
    GtkWidget *item=gtk_menu_item_new_with_label(text);
    g_object_set_data(G_OBJECT(item),"id",(gpointer)id);
    g_signal_connect(item,"activate",G_CALLBACK(activate),m);
    gtk_menu_shell_append(GTK_MENU_SHELL(m->menu),item);
    return 1;
}
int TrackPopupMenu(Menu *m,U f,int x,int y,int n,H h,const Rect *r) {
    gtk_widget_show_all(m->menu);
    GdkRectangle loc={x,y,1,1};
    gtk_menu_popup_at_rect(GTK_MENU(m->menu),gtk_widget_get_window(area),&loc,
                           GDK_GRAVITY_SOUTH_WEST,GDK_GRAVITY_NORTH_WEST,NULL);
    if(gtk_widget_get_visible(m->menu)) g_main_loop_run(m->loop);
    return m->selected;
}
int DestroyMenu(Menu *m) {
    gtk_widget_destroy(m->menu);
    g_object_unref(m->menu);
    g_main_loop_unref(m->loop);
    g_free(m);
    return 1;
}

// Bound decode dimensions before allocating an image-sized pixel buffer.
static void dimensions(GdkPixbufLoader *loader,int w,int h,gpointer data) {
    if(w<=0 || h<=0 || w>16384 || h>16384 || (int64_t)w*h>64000000) {
        *(gboolean*)data=FALSE;
        gdk_pixbuf_loader_set_size(loader,1,1);
    }
}
H renart_decode(const W *path,const guint8 *bytes,size_t len,U *size) {
    GdkPixbuf *raw=NULL;
    if(!path && !bytes) {
        if(!gdk_display_get_default()) return 0;
        raw=gtk_clipboard_wait_for_image(gtk_clipboard_get(GDK_SELECTION_CLIPBOARD));
    } else {
        gboolean ok=TRUE;
        GdkPixbufLoader *loader=gdk_pixbuf_loader_new();
        g_signal_connect(loader,"size-prepared",G_CALLBACK(dimensions),&ok);
        if(path) {
            g_autofree char *name=utf(path);
            FILE *fp=fopen(name,"rb");
            guint8 buf[32768];
            size_t count;
            if(!fp) ok=FALSE;
            while(ok && (count=fread(buf,1,sizeof buf,fp))>0)
                if(!gdk_pixbuf_loader_write(loader,buf,count,NULL)) ok=FALSE;
            if(fp) { if(ferror(fp)) ok=FALSE; fclose(fp); }
        } else if(!gdk_pixbuf_loader_write(loader,bytes,len,NULL)) ok=FALSE;
        if(!gdk_pixbuf_loader_close(loader,NULL)) ok=FALSE;
        if(ok) {
            raw=gdk_pixbuf_loader_get_pixbuf(loader);
            if(raw) g_object_ref(raw);
        }
        g_object_unref(loader);
    }
    if(!raw) return 0;
    GdkPixbuf *p=gdk_pixbuf_apply_embedded_orientation(raw);
    g_object_unref(raw);
    if(!p) return 0;
    size[0]=gdk_pixbuf_get_width(p);
    size[1]=gdk_pixbuf_get_height(p);
    return (H)p;
}
void renart_pixels(GdkPixbuf *p,U *dst) {
    int w=gdk_pixbuf_get_width(p),h=gdk_pixbuf_get_height(p),ch=gdk_pixbuf_get_n_channels(p);
    const guint8 *base=gdk_pixbuf_read_pixels(p);
    for(int y=0;y<h;y++) {
        const guint8 *s=base+y*gdk_pixbuf_get_rowstride(p);
        for(int x=0;x<w;x++,s+=ch) *dst++=((U)(ch==4?s[3]:255)<<24)|(s[0]<<16)|(s[1]<<8)|s[2];
    }
}
void renart_release(GdkPixbuf *p) { g_object_unref(p); }
int renart_encode(const W *path,const U *src,U w,U h,int kind) {
    g_autofree char *name=utf(path);
    gboolean jpeg=kind==1;
    GdkPixbuf *p=gdk_pixbuf_new(GDK_COLORSPACE_RGB,!jpeg,8,w,h);
    if(!p) return 0;
    for(U y=0;y<h;y++) {
        guint8 *d=gdk_pixbuf_get_pixels(p)+y*gdk_pixbuf_get_rowstride(p);
        for(U x=0;x<w;x++) {
            U c=*src++,a=c>>24;
            for(int k=16;k>=0;k-=8) {
                U v=(c>>k)&255;
                *d++=jpeg?((v*a+127)/255+255-a):v;
            }
            if(!jpeg) *d++=a;
        }
    }
    gboolean ok=jpeg?gdk_pixbuf_save(p,name,"jpeg",NULL,"quality","95",NULL):
        gdk_pixbuf_save(p,name,kind==2?"tiff":"png",NULL,NULL);
    g_object_unref(p);
    return ok;
}

#include "vector.h"
