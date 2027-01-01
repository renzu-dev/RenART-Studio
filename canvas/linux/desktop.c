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
    if (SDL_InitSubSystem(SDL_INIT_AUDIO)) return 0;
    SDL_AudioSpec fmt = {.freq=rate,.format=AUDIO_S16SYS,.channels=input?1:2,.samples=512};
    U id = SDL_OpenAudioDevice(NULL,input,&fmt,NULL,0);
    if (id) SDL_PauseAudioDevice(id,0);
    return id;
}
