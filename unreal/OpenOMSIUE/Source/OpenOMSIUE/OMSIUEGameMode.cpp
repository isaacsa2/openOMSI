#include "OMSIUEGameMode.h"
#include "OMSIUEBridgeActor.h"
#include "Engine/World.h"
#include "GameFramework/SpectatorPawn.h"

AOMSIUEGameMode::AOMSIUEGameMode()
{
    DefaultPawnClass = ASpectatorPawn::StaticClass();
}

void AOMSIUEGameMode::StartPlay()
{
    Super::StartPlay();
    if (UWorld* World = GetWorld())
    {
        FActorSpawnParameters Params;
        Params.SpawnCollisionHandlingOverride = ESpawnActorCollisionHandlingMethod::AlwaysSpawn;
        World->SpawnActor<AOMSIUEBridgeActor>(FVector::ZeroVector, FRotator::ZeroRotator, Params);
    }
}
