#pragma once
#include "CoreMinimal.h"
#include "GameFramework/GameModeBase.h"
#include "OMSIUEGameMode.generated.h"

UCLASS()
class OPENOMSIUE_API AOMSIUEGameMode : public AGameModeBase
{
    GENERATED_BODY()
public:
    AOMSIUEGameMode();
    virtual void StartPlay() override;
};
