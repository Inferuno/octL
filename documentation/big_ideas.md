# octL
These are my ideas for the os that I am sure about (may not have accurate representation).
I won't be formatting these nicely and fixing grammar here so it may, or may not be hard to read.

## Idea 01:
Everything is a box, I haven't come up with the structure since I'm still reading "Three Easy Pieces" (its hard to find time while building ADL lmao) but like a box has properties. So like, we could have a screen box of:
```
screen [
    name: "oled screen",
    company: "screen makers",
    height: 1042,
    width: 620,
    herts: 40,
]
```
thats an odd screen, guess the budget went to the oled :shrug:.

## Idea 02
There will be three system calls:
    - "read": read a file
    - "write": write to/edit/delete/modify a files contents
    - "drop": its based off of rusts drop, it says "I'm done with this box" and lets it go

## Idea 03
An app starts with nothing,

an app gets a box, nah... it gets a spot inside of a box.
So basically, an app has absolutely nothing, no root, no parent, no children.
Then it gets the ADL and gets the children in it, each child gets another child and settings or nothing, there is no parent access here.

So like a box will have no way to go up, because going up means that they can go up to the root.

## Idea 04
You can pull an app apart

This is also the feature that sets my OS **apart**... Ye that prolly didn't land but its fiiiiine.

So like you can take an ADL app and press like the menu key,
then click on a boxes border (under conditions that SOMETHING sets I don't have them planned yet)
you could easily just drag the box out of the app and (internally) nothing changes.

Soooo.. apps beinng boxes are not even better boxes.

!AnYwAyS!

## Idea 05
The OS has no concept of "admin", even to a top level app like the files app
it still only gets whats below it. If you want admin, you can edit the code yourself!

I'm saying no admin, because once you give somebody everything, then everything could be given away leading to... accidents!
So no admin means no way to loose everything.. accidentally.

I'll prolly have a config file that you can fork yourself to add admin in but that'd be intentionally so its fine!

## Idea 06
ADL apps can be changed WHILE being used,
so like pressing the read source button of idea 07 on an adl app allows you to edit the source ADL + ADLS, not the Rust or whatever language they may have used. And then the editting is a live edit, when you like save it it creates a copy and gets marked as a copy in the adl.toml

## Idea 07
Everything (allowed) has a read source button,
this doesn't mean you can edit it but like..

Have you ever wanted to just see how your settings app puts a setting in,
and you need to hunt through the ENTIRITY of that project, warranted its open source which it probably isn't but anyways..

My idea to fix that is to just display the source itself through a button directly,
so you can see how something does something without the hunt.

Obviously in the adl.toml it'll contain a rule saying that you can read the source, well maybe not but malleable doesn't cover it

idea 06 is malleable fyi/btw

## Idea 08
Deleting a file means its gone in an instant,
I don't want a trash can or anything that doesn't empty for a year and pretends to "save storage"
this just marks your files as "write overable" instantly, more like 10 minutes to an hour but same difference.

## Idea 09
octL is made for developers first, specifically open source, or "source avilable" blah blah blah. Uhhg I wish I could say no ai (code being taken to be trained with and whatnot) on this project at all but can't cuz "not open source" pshh~ I will be super openly anti-ai, and also, ai code is word than ai art. Anyways.

everything in octL is tuned for what I believe a developer would want, I as a developer but thats what custom and or MINE is. If you want to bring your ideas in, please do, well not know but like when I already have a bootable kernal go contribute I'm always open to it.

NOW ACTUALLY, writing this at 1am is not the best for me is it?

octL is made for developers, under the notion of less hotkeys, more right clicking but like good right clicking, no right click to 500 nested options.
Thats only one of the notion but like the open source haven, hopefully good docs, hopefully easilly readable and interactable code and hopefully actually enjoyable to work in.

SOOOOOO:
octL is focused on a developer using it, from the fact that it comes with a built in code editor (sorry yall, you should want one for the adl features if you would use octL) to native niche image type viewing to just much better management from the start that makes it easilly expandable and ready for growth.

## Idea 10
THis is a fancy one,
a Linux box, or well..
a canvas that runs Linux!

So basically, it creates a fake computer, like how Linux creates a fake Compuuter for Windows so it can play games, that will allow me to do things that octL can't:
    run chrome,
    games,
    stuff I can't make myself
if I make an os with no way to get stuff from the internet when it has internet, then even as a hobby os it feels off. So I decided to build the kernal the os, and then I can just hand a single singular box/app or whatever to a Linux to well.. run that app!

You won't be able to pull it apart since its not adl,
and that pull apart and source is like my entire reason someone should make a native app
