#import <Foundation/Foundation.h>
#import <ServiceManagement/ServiceManagement.h>
#include <string.h>

// Returns 0 on success, 1 when the service is unavailable, 2 on NSException or API failure.
int OpenPadSetLaunchAtLogin(int enabled, char *err, int err_len) {
    if (err && err_len > 0) {
        err[0] = '\0';
    }
    @try {
        if ([SMAppService class] == nil) {
            if (err && err_len > 0) {
                strncpy(err, "SMAppService class is unavailable", (size_t)err_len - 1);
            }
            return 1;
        }
        SMAppService *service = [SMAppService mainApp];
        if (service == nil) {
            if (err && err_len > 0) {
                strncpy(err, "SMAppService.mainApp returned nil", (size_t)err_len - 1);
            }
            return 1;
        }
        NSError *error = nil;
        BOOL ok = enabled ? [service registerAndReturnError:&error]
                          : [service unregisterAndReturnError:&error];
        if (!ok) {
            if (err && err_len > 0) {
                const char *reason = error.localizedDescription.UTF8String ?: "launch-at-login update failed";
                strncpy(err, reason, (size_t)err_len - 1);
            }
            return 2;
        }
        return 0;
    } @catch (NSException *exception) {
        if (err && err_len > 0) {
            NSString *text = [NSString stringWithFormat:@"%@: %@", exception.name, exception.reason ?: @""];
            strncpy(err, text.UTF8String ?: "NSException", (size_t)err_len - 1);
        }
        return 2;
    }
}
