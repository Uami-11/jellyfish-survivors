using Godot;
using System;
using System.ComponentModel;

public partial class SplashScreen : Node2D
{
	[Export] public AnimationPlayer anim;
	[Export] public PackedScene patrol;
	public override void _Ready()
	{
		anim.AnimationFinished += OnAnimationPlayerAnimationFinsihed;
	}

	public override void _Process(double delta)
	{
	}
	
	public void OnAnimationPlayerAnimationFinsihed(StringName animName)
	{
		GetTree().ChangeSceneToPacked(patrol);
	}
}
