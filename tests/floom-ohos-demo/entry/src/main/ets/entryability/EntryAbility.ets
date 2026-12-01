import { AbilityConstant, UIAbility, Want } from '@kit.AbilityKit';
import { hilog } from '@kit.PerformanceAnalysisKit';
import { window } from '@kit.ArkUI';
import nativeApi from 'libfloom_entry.so';

const TAG = 'FloomOHOS';

export default class EntryAbility extends UIAbility {
  onCreate(want: Want, launchParam: AbilityConstant.LaunchParam): void {
    hilog.info(0x0000, TAG, '%{public}s', 'Floom Ability onCreate');
    // A driven run names its address on the launch line
    // (`aa start ... --ps floom_drive 127.0.0.1:7912`): an ability cannot be
    // given an environment variable, and `param set` refuses `debug.*` here.
    const drive = want.parameters?.['floom_drive'];
    if (typeof drive === 'string' && drive.length > 0) {
      hilog.info(0x0000, TAG, 'driving on %{public}s', drive);
      nativeApi.drive(drive);
    }
  }

  onWindowStageCreate(windowStage: window.WindowStage): void {
    hilog.info(0x0000, TAG, '%{public}s', 'Floom Ability onWindowStageCreate');
    windowStage.loadContent('pages/Index', (err) => {
      if (err.code) {
        hilog.error(0x0000, TAG, 'Failed to load content: %{public}s', JSON.stringify(err));
        return;
      }
    });
  }

  onBackPressed(): boolean {
    // Forwarded to the framework, which records a Back event. `false` keeps the
    // system default (close the app) for the case where nothing claims it.
    nativeApi.back();
    return false;
  }
}
