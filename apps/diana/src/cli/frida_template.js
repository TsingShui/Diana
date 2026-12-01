import Java from 'frida-java-bridge';

const plan = __DIANA_HOOK_PLAN__;
const installed = new Set();

function notify(payload) {
    try {
        send({ tag: 'diana-hook', className: plan.className, ...payload });
    } catch (_) {
        // Observation must not affect the original call.
    }
}

function reportError(stage, error, identity = {}) {
    notify({ event: 'error', stage, ...identity, detail: String(error) });
}

function installMethod(wrapper, method) {
    const identity = { at: method.at, signature: method.signature };
    notify({ event: 'install-stage', stage: 'resolve-method', ...identity });
    let overload;
    let handle;
    try {
        const dispatcher = wrapper[method.name];
        if (!Array.isArray(dispatcher?.overloads)) {
            throw new Error('Java method is unavailable');
        }

        const matches = dispatcher.overloads.filter((candidate) => {
            const types = candidate.argumentTypes;
            return types.length === method.parameterTypes.length &&
                types.every((type, index) => type.className === method.parameterTypes[index]);
        });
        if (matches.length !== 1) {
            throw new Error(`Expected one overload for the argument types, found ${matches.length}`);
        }
        overload = matches[0];
        if (overload.holder.$className !== plan.className) {
            throw new Error('The matching overload belongs to a different declaring class');
        }
        const methodId = overload.handle;
        if (methodId == null || methodId.isNull()) {
            throw new Error('The matching overload has no Java method handle');
        }
        handle = methodId.toString();
    } catch (error) {
        reportError('resolve-method', error, identity);
        return;
    }

    if (installed.has(handle)) {
        return;
    }

    try {
        notify({ event: 'install-stage', stage: 'install-hook', ...identity });
        if (overload.implementation !== null) {
            throw new Error('The matching overload already has an implementation replacement');
        }
        overload.implementation = function (...args) {
            notify({ event: 'call', ...identity });
            return overload.apply(method.isStatic ? wrapper : this, args);
        };
        installed.add(handle);
        notify({ event: 'installed', ...identity });
    } catch (error) {
        reportError('install-hook', error, identity);
    }
}

globalThis.installDianaHooks = function (loader) {
    try {
        if (!Java.available) {
            throw new Error('Java is unavailable');
        }
        Java.perform(() => {
            let wrapper;
            let stage = 'check-loaded';
            try {
                if (!Java.enumerateLoadedClassesSync().includes(plan.className)) {
                    notify({
                        event: 'install-skipped',
                        stage,
                        detail: 'The target class name is not loaded in this process'
                    });
                    return;
                }
                stage = 'use-class';
                notify({ event: 'install-stage', stage });
                const factory = loader == null ? Java.classFactory : Java.ClassFactory.get(loader);
                wrapper = factory.use(plan.className);
            } catch (error) {
                reportError(stage, error);
                return;
            }

            for (const method of plan.methods) {
                installMethod(wrapper, method);
            }
        });
    } catch (error) {
        reportError('java-perform', error);
    }
};
