// Pulso Pixel: Travesía para iPhone.
// Todo el juego está en Rust (rust/ios/libpulso_travesia.a). Este archivo solo lo arranca y
// conecta su ventana con una escena de UIKit, que desde iOS 27 es obligatoria.
#import <UIKit/UIKit.h>
#import <AVFoundation/AVFoundation.h>
#import <objc/message.h>

extern void pulso_main(void);                // arranca el juego (no regresa)
extern void *pulso_ios_view(void);           // la vista OpenGL ES que creó el juego
extern void *pulso_ios_view_controller(void);
extern void pulso_audio_resume(void);        // vuelve a encender el sonido

// Sonido «ambiente»: se mezcla con tu música y respeta el interruptor de silencio.
static void pulso_audio_on(void) {
    AVAudioSession *session = AVAudioSession.sharedInstance;
    [session setCategory:AVAudioSessionCategoryAmbient error:nil];
    [session setActive:YES error:nil];
}

@interface PulsoSceneDelegate : UIResponder <UIWindowSceneDelegate>
@property (strong, nonatomic) UIWindow *window;
@end

@implementation PulsoSceneDelegate

- (void)scene:(UIScene *)scene
    willConnectToSession:(UISceneSession *)session
                 options:(UISceneConnectionOptions *)connectionOptions {
    UIWindowScene *windowScene = (UIWindowScene *)scene;
    UIView *view = (__bridge UIView *)pulso_ios_view();
    if (view == nil) {
        return;
    }
    // El juego creó su ventana al arrancar; aquí la movemos a la escena y la mostramos.
    UIWindow *window = view.window;
    if (window != nil) {
        window.windowScene = windowScene;
        window.frame = windowScene.coordinateSpace.bounds;
    } else {
        window = [[UIWindow alloc] initWithWindowScene:windowScene];
        window.rootViewController = (__bridge UIViewController *)pulso_ios_view_controller();
    }
    self.window = window;
    [window makeKeyAndVisible];
}

// Con escenas, UIKit ya no avisa a la app al activarse o pausarse: se lo reenviamos al juego.
- (void)forwardToApp:(SEL)selector {
    UIApplication *app = UIApplication.sharedApplication;
    id delegate = app.delegate;
    if ([delegate respondsToSelector:selector]) {
        ((void (*)(id, SEL, id))objc_msgSend)(delegate, selector, app);
    }
}

- (void)sceneDidBecomeActive:(UIScene *)scene {
    pulso_audio_on();
    pulso_audio_resume();
    [self forwardToApp:@selector(applicationDidBecomeActive:)];
}

- (void)sceneWillResignActive:(UIScene *)scene {
    [self forwardToApp:@selector(applicationWillResignActive:)];
}

@end

int main(int argc, char *argv[]) {
    @autoreleasepool {
        pulso_audio_on();
        // al terminar una llamada o una alarma, el sonido vuelve solo
        [NSNotificationCenter.defaultCenter
            addObserverForName:AVAudioSessionInterruptionNotification
                        object:nil
                         queue:NSOperationQueue.mainQueue
                    usingBlock:^(NSNotification *note) {
                        NSNumber *type = note.userInfo[AVAudioSessionInterruptionTypeKey];
                        if (type.unsignedIntegerValue == AVAudioSessionInterruptionTypeEnded) {
                            pulso_audio_on();
                            pulso_audio_resume();
                        }
                    }];
        pulso_main();  // crea la app con UIKit + OpenGL ES y no regresa
    }
    return 0;
}
