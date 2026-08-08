export interface DayPlan {
  dayId: 'monday' | 'tuesday' | 'wednesday' | 'thursday' | 'friday' | 'saturday' | 'sunday';
  dayNameFrench: string;
  dayNameLatin: string;
  languages: string[]; // language codes or 'revisions'
  customNotes?: string;
  completed?: boolean;
}

export interface WeeklyPlannerState {
  dailyAlways: string[]; // ['lat', 'grc']
  schedule: DayPlan[];
}

export const DEFAULT_WEEKLY_PLAN: WeeklyPlannerState = {
  dailyAlways: ['lat', 'grc'],
  schedule: [
    {
      dayId: 'monday',
      dayNameFrench: 'Lundi',
      dayNameLatin: 'Dies Lunae',
      languages: ['deu'],
      customNotes: 'Grammaire & vocabulaire allemand',
      completed: false
    },
    {
      dayId: 'tuesday',
      dayNameFrench: 'Mardi',
      dayNameLatin: 'Dies Martis',
      languages: ['ita'],
      customNotes: 'Conjugaison & lecture italien',
      completed: false
    },
    {
      dayId: 'wednesday',
      dayNameFrench: 'Mercredi',
      dayNameLatin: 'Dies Mercurii',
      languages: ['ell'],
      customNotes: 'Déclinaisons & conversation grec moderne',
      completed: false
    },
    {
      dayId: 'thursday',
      dayNameFrench: 'Jeudi',
      dayNameLatin: 'Dies Iovis',
      languages: ['deu'],
      customNotes: 'Pratique des cas & déclinaisons allemandes',
      completed: false
    },
    {
      dayId: 'friday',
      dayNameFrench: 'Vendredi',
      dayNameLatin: 'Dies Veneris',
      languages: ['ita'],
      customNotes: 'Passato prossimo & subjonctif italien',
      completed: false
    },
    {
      dayId: 'saturday',
      dayNameFrench: 'Samedi',
      dayNameLatin: 'Dies Saturni',
      languages: ['ell'],
      customNotes: 'Lecture & vocabulaire grec moderne',
      completed: false
    },
    {
      dayId: 'sunday',
      dayNameFrench: 'Dimanche',
      dayNameLatin: 'Dies Solis',
      languages: ['revisions'],
      customNotes: 'Révisions globales de la semaine',
      completed: false
    }
  ]
};
