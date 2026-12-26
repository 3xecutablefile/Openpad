#import <Foundation/Foundation.h>
#import <objc/message.h>
#import <objc/runtime.h>
#include <string.h>

static void copy_error(char *err, int err_len, NSString *text) {
    if (!err || err_len <= 0) {
        return;
    }
    const char *utf8 = text.UTF8String ?: "launch-at-login failed";
    strncpy(err, utf8, (size_t)err_len - 1);
    err[err_len - 1] = '\0';
}

// Runtime dispatch keeps this compiling on SDKs whose headers omit +mainApp.
// Returns 0 on success, 1 when the service is unavailable, 2 on NSException or API failure.
int OpenPadSetLaunchAtLogin(int enabled, char *err, int err_len) {
    if (err && err_len > 0) {
        err[0] = '\0';
    }
    @try {
        Class cls = NSClassFromString(@"SMAppService");
        if (cls == Nil || ![cls respondsToSelector:@selector(mainApp)]) {
            copy_error(err, err_len, @"SMAppService.mainApp is unavailable");
            return 1;
        }
        id service = ((id (*)(id, SEL))objc_msgSend)(cls, @selector(mainApp));
        if (service == nil) {
            copy_error(err, err_len, @"SMAppService.mainApp returned nil");
            return 1;
        }
        SEL selector = enabled ? @selector(registerAndReturnError:) : @selector(unregisterAndReturnError:);
        if (![service respondsToSelector:selector]) {
            copy_error(err, err_len, @"SMAppService login-item selector is unavailable");
            return 1;
        }
        NSError *error = nil;
        BOOL ok = ((BOOL (*)(id, SEL, NSError **))objc_msgSend)(service, selector, &error);
        if (!ok) {
            copy_error(err, err_len, error.localizedDescription ?: @"launch-at-login update failed");
            return 2;
        }
        return 0;
    } @catch (NSException *exception) {
        copy_error(err, err_len, [NSString stringWithFormat:@"%@: %@", exception.name, exception.reason ?: @""]);
        return 2;
    }
}
