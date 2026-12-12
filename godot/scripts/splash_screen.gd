extends Control

@export var next_scene: PackedScene

@onready var logo: TextureRect = $Logo
@onready var jingle: AudioStreamPlayer = $Jingle

var _transition_started := false


func _ready() -> void:
	logo.modulate.a = 0.13333334
	jingle.play()

	var tween := create_tween()
	tween.tween_property(logo, "modulate:a", 1.0, 0.4)
	tween.tween_interval(1.6)
	tween.tween_property(logo, "modulate:a", 0.13333334, 0.9)
	tween.tween_interval(0.1)
	tween.tween_callback(_change_to_next_scene)


func _change_to_next_scene() -> void:
	if _transition_started:
		return
	_transition_started = true

	if next_scene:
		get_tree().change_scene_to_packed(next_scene)
	else:
		get_tree().change_scene_to_file("res://scenes/main_menu.tscn")
